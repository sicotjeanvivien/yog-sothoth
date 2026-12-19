# yog-persistence

PostgreSQL adapter for yog-sothoth. Concrete implementations of the repository
traits declared in `core`, the migration suite, and the one-shot `yog-migrate`
binary that applies it. No business logic lives here — and no other crate
writes SQL.

For the workspace-level picture (dependency graph, conventions, database
roles table, recipes), see [`crates/README.md`](../README.md). For the full
migration conventions, see [`migrations/README.md`](./migrations/README.md).

---

## Layout

```
persistence/
├── migrations/              ← sqlx migrations, forward-only (001_baseline.sql, then 002 onward)
│   └── README.md            (forward-only convention, GRANT policy, workflow)
├── .sqlx/                   ← committed offline query cache (see below)
├── sqlx.toml                ← macro config: NUMERIC → BigDecimal (see below)
├── src/
│   ├── backup/              ← the dump side: PgTools (the client programs),
│   │                          DumpStream (pg_dump), ReadabilityCheck (pg_restore)
│   ├── database.rs          ← Database::connect / close, run_migrations,
│   │                          run_script — connections, no query of its own
│   ├── error.rs             ← MigrationError, BackupError
│   ├── health.rs            ← PgHealthChecker
│   ├── server_info.rs       ← PgServerInfo: the server's versions
│   ├── repositories/        ← one impl per domain repository trait
│   │   ├── analytic/        (the analytic writer's cycle, and one module per
│   │   │                     protocol for its facts — DAMM v2 today)
│   │   ├── helper/          (pubkey/u64/u128 conversions, pagination helpers,
│   │   │                     sqlx error mapping, event_page for the on-chain
│   │   │                     lists' cursor and page cut, live_records for the live reads,
│   │   │                     series_bounds for the buckets of a measure's series)
│   │   ├── meteora/damm_v2/ (per-event-kind event repositories — 19 today —
│   │   │                     plus the cp-amm pool-properties satellite)
│   │   ├── meteora/dlmm/    (the DLMM pool-properties satellite; no event
│   │   │                     repositories yet)
│   │   ├── pool/, pool_current_state.rs (the registry, and the catalog the API pages:
│   │   │                     a page of keys first, then their entries)
│   │   ├── swap_activity/, pool_creations/, liquidity_moves/, discovered_tvl/, protocol_tvl.rs,
│   │   │   claim_totals/, position_first_deposits/, position_change_counts/
│   │   │                     (the produced resources the API reads by scope:
│   │   │                     every protocol, one protocol, one pool)
│   │   ├── swap_event/, liquidity_change_event/, pool_creation_event/, …, pool_change_event/
│   │   │                     (the on-chain lists, paged; each `live.rs` — all but
│   │   │                     swap_event/ — reads them live for /api/live, one
│   │   │                     function pair per table)
│   │   ├── protocol_activity.rs, token_activity/ (the frozen hours every
│   │   │                     measure is read over; the tokens by volume)
│   │   ├── signal/, swap_flow/, liquidity_flow/
│   │   ├── rotation_runs/ (PgRotationRunRepository: the rotation runs yog-analytic drew)
│   │   ├── token_tvl/, vesting_unlock/ (the TVL by token and the vesting releases of the
│   │   │                     last reading, each read with its reading: cursor.rs its keys,
│   │   │                     query.rs one statement per order, page.rs the page, rows.rs)
│   │   ├── token_metadata/, token_price/, network_status/, watched_pool/,
│   │   │   observed_slots.rs (the slots each ingestion session watched)
│   │   ├── announcement/
│   │   ├── api_key.rs (the API keys: ApiKeyRepository, the operator's, and ApiKeyLookup, the api's; rows.rs)
│   │   ├── materialization_backlog/ (reads `yog_cagg_materialization_backlog()`,
│   │   │                     migration 013)
│   │   └── event_freshness.rs
│   └── bin/
│       ├── migrate.rs       ← yog-migrate binary (migrate / setup-roles /
│       │                      seed-watched-pools / bootstrap / the API-key
│       │                      commands)
│       ├── migrate/
│       │   ├── lint.rs      ← test-only: the rules yog-migrate imposes on the
│       │   │                  migrations it applies (see below)
│       │   └── lint_tests.rs
│       └── scripts/         ← the provisioning SQL, `include_str!`d into it
│           ├── setup_roles.sql         (roles + structural privileges, admin)
│           └── setup_watched_pools.sql (startup allowlist seed, admin)
└── tests/                   ← DB-backed integration tests (feature `integration-tests`)
    ├── main.rs              ← the ONLY test target; declares every file below
    ├── helpers.rs           ← shared sentinels (pk, sg, ts)
    └── <subject>.rs         ← one file per event / read path
```

### `bin/migrate/lint.rs` — the rules `yog-migrate` imposes on its migrations

DB-free unit tests over `migrations/*.sql`, chiefly one rule: **every index is
named**. Postgres truncates a generated index name to 63 bytes, our table names
leave almost nothing for the suffix, and two already truncate onto the same name
— so the second one carries a `1` that would move if a third table joined them.
Naming the index removes the question rather than answering it; the same applies
to `create_hypertable`, which is asked for `create_default_indexes => FALSE` so
its default index is written out too.

```bash
cargo test -p yog-persistence --bin yog-migrate
```

They sit with the binary rather than in the library because `migrations/` is
`yog-migrate`'s subject — this crate binds the processes to the database, that
binary owns how the schema changes — and they stay *tests* rather than a runtime
check: a migration that breaks a naming convention is badly written, not
dangerous to apply, so the sanction is a red pull request, not a blocked
deployment.

They bind migrations from `010` on. `001`–`009` are frozen history and break the
rule 70 times; that count is asserted, so the boundary is a fact rather than an
intention. The rule itself, with the naming budget, is in
[`migrations/README.md`](migrations/README.md).

## Repository implementations

One `Pg*Repository` per domain trait. Each takes a `PgPool` in its constructor;
the pool is owned by the consumer — each binary instantiates its own pool with
its own role credentials.

```rust
pub struct PgMeteoraDammV2SwapEventRepository { pool: PgPool }

#[async_trait]
impl MeteoraDammV2SwapEventRepository for PgMeteoraDammV2SwapEventRepository {
    // sqlx::query! / query_as! against self.pool,
    // errors mapped via map_sqlx_error,
    // row → domain conversion via TryFrom<XxxRow> in the sibling rows.rs.
}
```

Row types follow the convention `Row + TryFrom<XxxRow> for XxxDomain`: SQL
types in (`String`, `i64`, `BigDecimal`, …), domain types out (`Pubkey`,
`u64`, `u128`, …). Any parsing failure surfaces as
`RepositoryError::Integrity`. `map_sqlx_error` translates `sqlx::Error`
variants into the right `RepositoryError` semantic (`NotFound`, `Conflict`,
`Timeout`, `Backend`, `Integrity`).

## Per-protocol table strategy ("voie 3")

Each `(protocol, event_kind)` combination has its own SQL table, named
`<platform>_<product>_<event_kind>_events` — nineteen `meteora_damm_v2_*_events`
tables today. Each table holds only the columns relevant to its protocol: no
NULL columns for incompatible fields, no generic JSONB blob. When DLMM or
another protocol lands, it gets sibling tables with their own schemas.

For unified reads, twelve cross-protocol SQL **VIEW**s (baseline §14:
`swap_events`, `liquidity_events`, `claim_position_fee_events`,
`claim_reward_events`, `claim_protocol_fee_events`, the six reward ones from
`initialize_reward_events` to `withdraw_dead_liquidity_reward_events`, and
`split_position_events`) expose the slim common columns plus a synthesised
`protocol` column. Each has a single DAMM v2 branch today; another protocol
adds a `UNION ALL` branch. Protocol-specific columns are *not* in the VIEWs —
code that needs them reads the underlying table. The other DAMM v2 tables
(the rest of the position lifecycle, pool admin) have no VIEW and are read
per-protocol directly.

Cross-protocol concepts stay generic, single-table: `pools`,
`pool_current_state`, `watched_pools`, `network_status`, `observed_slot_ranges`, `token_metadata`,
`token_prices`, `token_last_price` — and `signals`, where the discrimination is two *columns*
(`detector`, `protocol`), not per-anything tables: a signal is a uniform
conclusion, not a heterogeneous event.

### The unique key of an event table

Every event table carries `slot`, `event_index` and `transaction_index`, and
its idempotency guard is **`(signature, event_index, timestamp)`** — one rule
for all nineteen (baseline §12). `timestamp` is in the key because TimescaleDB
requires the partitioning column in a unique index, not to discriminate.

Before that migration the key was `(signature, timestamp)`, which cannot tell
apart the events of a transaction routed across several pools: with
`ON CONFLICT DO NOTHING` and a discarded `rows_affected`, every hop but one was
dropped without an error, a log or a metric — 3,4 % to 8,0 % of a pool's swaps,
the rate rising with how central the pool is to routing. Five tables had grown
their own discriminant (`reward_index`, `second_position`); those columns
remain as data but left the key, because `event_index` is strictly more general
and covers the fourteen kinds that never had one.

Two consequences when you add an event table:

- Give it the three columns and that key — the gabarit in
  `migrations/README.md` has the exact DDL.
- Have its `insert` return `InsertOutcome::from_rows_affected(…)`. Returning
  `Ok(())` re-creates precisely the blindness above.

### The ordering key of the `pool_current_state` projection

The same three columns land on the projection as `last_slot`,
`last_event_index`, `last_transaction_index` (baseline §4), and its upsert
guard compares them **as a tuple**:

```sql
WHERE (last_slot, COALESCE(last_transaction_index, 0), last_event_index)
    < (EXCLUDED…)
```

`last_event_at` is still written, but it stopped ordering anything. It came from `blockTime`, so a second, and 56 % of
swaps share theirs with another swap of the same pool: ordering on it rejected
**a third of all state updates**, and labelled them `stale` as though they were
healthy concurrency.

Two things to know before touching this query:

- **It is a CTE, not a bare `INSERT`, on purpose.** A guarded `ON CONFLICT`
  returns no row when the guard fails, so the statement could never say *why*.
  The `previous` CTE reads the pre-statement snapshot in the same round-trip,
  which is what lets the upsert report a `same_slot_ambiguity` — and that
  report is a **lower bound** under concurrency, because the guard is
  re-evaluated against the latest committed row while the CTE is not. The
  method's doc-comment carries the detail.
- **Within one slot the order is partial and biased**, not a coin flip:
  `event_index` numbers the inner instructions of one transaction to the
  program, so comparing it
  across two ranks unlike things, and the largest index wins. It is kept
  because it is order-independent — a replay reproduces the same final state —
  where last-writer-wins would be unbiased and non-deterministic. gRPC closes
  the gap by filling `transaction_index`, with no further migration.

## Choosing how to write a query

A query-builder/ORM migration (SeaQuery et al.) was evaluated in June 2026 and
**rejected**: it builds SQL at runtime, losing the `query!` compile-time schema
check, and is worse on the CTE/LATERAL queries that actually hurt. Pick by
query shape:

- **Simple / static** → `sqlx::query!` / `query_as!` inline. The default.
- **Big but static** → prefer a **SQL VIEW** in a migration when the query is
  reusable or decomposable (e.g. `meteora_damm_v2_swap_events_hourly_priced`,
  migration 002, which factors the per-`(pool, hour)` effective prices of the
  activity view); the slim
  `SELECT … FROM <view>` stays a checked `query!`. Otherwise
  `query_file!("….sql")`.
- **Dynamic** (shape varies from user input) → `QueryBuilder`, covered by
  integration tests. No read takes this shape today: `QueryBuilder` only builds
  the runtime-sized `VALUES` lists of the batch inserts.

A plain VIEW gives **no** performance gain — Postgres inlines it. Choose a
VIEW for readability; the perf tool is materialization (the hourly continuous
aggregates), which precomputes at the cost of staleness.

⚠️ **Inlining is not deduplication.** A view that reads a table its *caller*
also reads gets scanned separately: the plan then holds two scans of the same
hypertable. Migration 002 hit exactly that — the effective-price view was first
joined *alongside* the swap cagg, and the protocol totals scanned the swap
hypertable twice. The fix is for the view to carry the base columns through so the caller
selects from it alone.

⚠️ **And a CTE referenced twice is materialized, which stops predicates from
descending.** Since Postgres 12 a `WITH` is inlined only when referenced *once*;
past that it is materialized, and the caller's `WHERE` is applied *after*.
`meteora_damm_v2_pool_hourly_activity` is in that case today — its four CTEs are
each read twice (once by the `buckets` UNION, once by the final `LEFT JOIN`), so
a single-pool read aggregates the whole swap hypertable and filters afterwards.
Known, not yet fixed.

So the check on a new view over a cagg is **two** things, and the second is the
one that gets forgotten:

```sql
EXPLAIN (COSTS OFF) SELECT … FROM <view> WHERE pool_address = '…' AND bucket > …;
```

1. count the `_hyper_*_chunk` scans — more than one means the base table is read
   twice;
2. check **where the predicate lands**. `Filter:` on a `CTE Scan` means it did
   not descend and the aggregate ran over everything; you want the condition on
   the chunk scan itself.

**A list ranks its facts, then names its page.** `ORDER BY … LIMIT` and the cursor's filter go in a
subquery on the table of the facts alone; what names a row (`pools`, `token_metadata`) joins on the
rows it keeps, and the order is said again outside it. Joined first, the page pays those lookups for
its whole window, and only the planner's choice decides: the same shape read 30 days of rotation runs
through all of `pools` and 30 days of moves through six rows. The ranking itself still reads the
window; only the date orders can stop early, on their index, and a far page only if the cursor's date
is also compared alone (`<= COALESCE($n, 'infinity')`, `>= COALESCE($n, '-infinity')` for an
ascending order): the `OR` that breaks its ties does not bound the scan. A writer that values every
fact joins them all.

## USD valuation: which price, and what "unknown" means

Two conventions coexist, and mixing them is a real risk that nothing in the
schema prevents. The rule, written down here because the audit of 3 August 2026
found it stated nowhere:

| kind | what it measures | price used |
|---|---|---|
| **stock** — TVL, reserves, composition | a balance at an instant | the **latest known** price |
| **flow** — volume, fees, liquidity moved | what happened over a window | the **trade-time** price, as of each hourly bucket |

This is the standard practice and each is right for its own quantity, but the
two are **not interchangeable**. ⚠️ A ratio that crosses them is wrong even
though both halves are correct: a "turnover = volume / TVL" — a natural product
ask — would divide a trade-time numerator by a current-price denominator. If
such a metric is ever added, pick one convention for both halves.

**One definition per rule** (migrations 024–027). `yog_token_amount` is the
only place a raw amount is divided by `10^decimals`. `yog_amount_usd` values it
at a price. `yog_moved_amount_usd` adds the **empty leg** for an
amount that moved: zero moved is worth zero without a price or a scale.
`yog_price_asof(mint, at)` is the schema's only reader of `token_prices`: the last
observation at or before `at`, within the as-of bound below — the raw quote, so
what history shows never moves. ⚠️ It reads the table as its caller, not as the
owner of the view that calls it: a role reading a valued view needs its own
`SELECT` on `token_prices`.
Postgres inlines all four. `tests/amount_usd.rs` reads every view and
function of `public` and every `.rs` and `.sql` of `src/`, and fails on any
other scaling by ten (`POWER(10`, `pow(10`, `10 ^`), on the empty leg written
around `yog_amount_usd`, and on a plan where one of the three amount functions
is not inlined; `tests/price_staleness.rs` does the same for `yog_price_asof`
on the five valued views.

`yog_market_believed(mint, quote)` (046) is the one rule for a quote our pools
contradict: none past `yog_market_over_pool_max()` times the token's ceiling.
`token_stock_price` holds a stock to it, yog-analytic a flow, once, when it writes
it, through `yog_market_believed_asof`. It reads the ceilings as its caller: a
role reading `pool_current_tvl` needs `SELECT` on `analytic_token_pool_ceilings`.
`price_staleness::the_stock_rule_is_inlined` fails on a plan of `pool_current_tvl`
that calls it.

### How old a price may be (migration 005)

A price observation has a **validity window**; outside it there is no price, only
a NULL. The two conventions above take the bound from a different reference
point, and confusing the two is how it gets written wrong:

| convention | bound | measured against |
|---|---|---|
| **stock** / latest | `yog_price_max_age_latest()` — 15 min | `now()` |
| **flow** / as-of | `yog_price_max_age_asof()` — 1 h | the bucket's start, or the event's own timestamp |

⚠️ The as-of bound is **never** measured against `now()`. A bucket from ten days
ago valued by a price from ten days ago is correct; bounding it on the present
would erase the whole history.

⚠️ "1 h" is measured from the bucket's **start**, so for `[10:00, 11:00)` the
accepted window is `[09:00, 10:00]` — the hour *before* the bucket, never inside
it. A trade at 10:59 can therefore carry a price 1 h 59 m older than itself, and
a price fetched at 10:30 is rejected. Up to two bucket widths per event, not one.

⚠️ **An as-of gap never heals.** The latest bound recovers on the next
`yog-context` tick; the as-of one does not — the worker only inserts at
`fetched_at = now()` and there is no backfill, so a context outage leaves a
*permanent* hole in `volume_usd` / `fees_usd` / `liquidity_*_usd` for the buckets
it spans. Intended (a wrong number is worse than an absent one, and the coverage
counters surface the absence), but it is a trade, not a free win.

Both intervals are SQL functions, declared once in migration 005: the as-of one
is called by `yog_price_asof`, the latest one by the current-price views. They
are `IMMUTABLE`, so the planner folds them and the bound becomes an *index
condition* on `idx_token_prices_mint_recent` rather than a filter. **Do not
inline the interval literal** — the rule previously lived at one site out of
seventeen, which is exactly how it got lost.

One consequence worth knowing before you touch a valuation view:
`pool_current_tvl` goes NULL when `yog-context` stops refreshing prices, so a
dead enrichment loop makes the TVL *disappear* rather than freeze at a stale
figure. Its two sides (`value_a_usd`, `value_b_usd`, migration 019) go NULL each
on its own price, read from `token_stock_price` (045), which drops a market
price more than `yog_market_over_pool_max()` times its token's ceiling — the
highest price our pools' trades gave it over `yog_pool_witness_window()`, a
trade paying less than `yog_pool_witness_min_usd()` for it witnessing nothing.
`tvl_usd` sums the sides valued, a side without a price counting 0 (034), and
goes NULL only when neither is; `tvl_complete_usd` is NULL as soon as one side
is. `tvl_drain` reads the second: a drain over half a pool is not a drain, and
the detector must not compute it against a quote from yesterday either.

`price_staleness.rs` enumerates the views, materialized views and functions
reading `token_prices` or `token_last_price`. Any reader of `token_prices` but
`yog_price_asof` fails, even a bounded copy of its lookup. The others fail when
their **bound count differs from their lookup count** — per lookup, not per
view — or when no lookup can be counted at all. So a view added later cannot
quietly opt out. It is a tripwire for the forgotten site, not a proof:
substring counting cannot tell two bounds on one lookup from one bound each.
The same file fails on a plan where `yog_price_asof` is not inlined.

Note what this does *not* cover: a mint carries no price at all before
`yog-context` first knows it. That is **absence**, not expiry, and no staleness
bound reaches it — see the implied price below.

### The last price of each token (migration 017)

`token_last_price` holds one row per token: the most recent price written for
it. `insert_batch` writes it in the statement that inserts into `token_prices`,
so its only writer is `yog_context`, and an older price never replaces a newer
one. `pool_current_tvl` joins it under the latest bound instead of searching the
hypertable twice per pool: its cost follows the tokens, not the pools.

It holds the last price of every token in the series: 017 filled the 15-minute
window, 018 every token.

⚠️ A write to `token_prices` outside `insert_batch` — a raw fixture, a repair
that deletes rows — leaves this table behind. After a repair, re-run the
`INSERT … ON CONFLICT` of 018: it sets every token still in the series to its
latest row. Tests price through `helpers::price_mint_since` and
`helpers::price_at`; raw SQL stays for the prices the writer refuses.

### How the price series is stored (migrations 011 and 041)

`token_prices` is cut in 1-day chunks, each compressed a day after it closes and
rolled up by week once compressed, segmented by `mint` and ordered by
`fetched_at DESC` (041 over the 7 and 7 days of `001` and `011`): about two days stay
uncompressed. It has no retention — a dropped price is a bucket unvalued for good —
so the weekly rollup is what keeps its chunk count, and the locks a dump or an
unbounded lookup takes on every chunk, where they were. Its price: a rolled-up week
keeps the batches of its seven days side by side, ~120 rows per mint each instead of
one of ~840, ~46 % larger compressed than a week compressed whole (measured in
review of 041). ⚠️ The rollup joins a chunk only to the fully compressed chunk just
before it.
`tests/price_compression.rs` holds the settings and the lookups over compressed
chunks.

### Three ways to say "we don't know", and what each one does

A missing price does not behave the same way everywhere in the chain:

| mechanism | effect | where |
|---|---|---|
| `INNER JOIN token_metadata` | the row **disappears** | §15's `pool_tokens` CTE — unresolved mints. `reward_v` dropped it in **010**, the swap path in **002** |
| `LEFT JOIN LATERAL` on the price | the value is **NULL**, and NULL propagates through the whole arithmetic expression | the valuation CTEs |
| ~~`COALESCE(…, 0)` downstream~~ | ~~NULL becomes a **hard zero**~~ | **removed in migration 006** — see below |

The third mechanism is gone from the signal-engine flow repositories, and it is
not coming back: coalescing the two swap directions *independently* turned one
missing price into `(0 − X)/X = −1.0` exactly, a guaranteed maximum-magnitude
`flow_imbalance` Critical on a possibly balanced pool. The rule is now:

> **A flow whose window is not entirely valuable is UNKNOWN, not zero.**

Expressed identically at both call sites, over a `valuation_complete` column the
two flow views carry:

```sql
CASE WHEN bool_and(valuation_complete) THEN SUM(<column>) END
```

**The same rule, one level lower, when the aggregation is inside the view.**
`reward_v` (migration **010**) aggregates ACROSS the reward mints of one
`(pool, hour)` — the aggregate underneath groups by `mint_reward` too — so its
sub-total needs no window at all to appear. There is no repository to carry the
flag, so the `bool_and` sits in the CTE, over a per-row predicate rather than a
published column:

```sql
CASE WHEN bool_and((price IS NOT NULL AND decimals IS NOT NULL)
                   OR COALESCE(amount, 0) = 0)
     THEN SUM(yog_moved_amount_usd(amount, decimals, price))
END
```

⚠️ The `COALESCE` around the amount is not noise: `bool_and` ignores NULLs, so
a bare `amount = 0` on a nullable amount hands back the sub-total the guard
exists to forbid. Every operand of the predicate has to be an `IS NOT NULL`
test or `COALESCE`-d, which is what makes it total.

Read the two mechanisms separately: the inner `yog_moved_amount_usd` is the **empty leg** (a
mint that paid out nothing is worth zero without any price), the outer
`bool_and` is **completeness** (one mint that did pay out and cannot be valued
makes the hour unknown). Neither substitutes for the other.

⚠️ **`bool_and` is not decoration.** Dropping the `COALESCE` alone is *not
enough*: `SUM` skips NULLs by itself, so a window where only some hours are
valuable returns a **sub-total with no NULL anywhere** — the silent half of the
defect, and the one that costs a missed signal rather than a false one.
Requiring the whole window makes the sub-total unrepresentable.

`SUM` skipping NULLs is also why the analytics repositories ship **coverage
counters**
next to the sums (`pool_hours_valued` / `pool_hours` for the swaps,
`moves_valued` / `moves`, `claims_valued` / `claims`, `deposits_valued` / `deposits`, `pools_priced` /
`pools_unvalued` for the TVL): the value alone cannot say how complete it
is. Adding a new aggregate over a valued view means adding its coverage too.

⚠️ **A coverage denominator must be counted where the rows still exist.** The
first mechanism above deletes rows, so counting over a view that INNER-joins
`token_metadata` counts only the buckets that *survived* — and reports 100 %
over a window whose unresolved-mint pools were dropped whole. That is why
`meteora_damm_v2_swap_events_hourly_priced` LEFT-joins metadata: the bucket
stays, unvaluable, and lands in the denominator instead of vanishing from both
sides of the ratio.

### The implied price (migration 002)

For **swaps only**, when one of the two tokens has no observed price, the
bucket is valued through the exchange rate its own swaps traded at, anchored on
the other token's observed price — exposed per (pool, hour) by
`meteora_damm_v2_swap_events_hourly_priced`, with `price_a_implied` /
`price_b_implied` saying when it was used.

The rule and its boundary:

- it is a **measurement**, not an extrapolation — the rate comes from trades
  inside that hour, and anchoring on the hard asset (SOL, USDC) is also the
  more robust choice;
- ⚠️ **it is net of the trading fee, and the bound is unknown.** `amount_in`
  includes the fee and `amount_out` does not, so a one-directional hour yields
  `implied = true × (1 − f)` — i.e. `volume_usd` measures the **output** leg,
  where a both-priced bucket measures the **input** leg. Two conventions in one
  column, selected by whether a price was observed. The algebra cancels when
  the hour's flow is balanced, but that case is rare in practice (**35 of 36
  implied buckets were one-directional** on 5 August 2026 — a token thin enough
  to need the fallback trades one way at a time). **`f` is now readable**, which
  it was not when 002 shipped: `pools.fee_bps` is still the genesis cliff — off
  by ×5 and ×49 where it was checked — but migration 004 stores the decay curve
  and `amm::damm_v2::base_fee_numerator_at` evaluates it, so the fee actually in
  force is available to bound this error. ⚠️ Available, **not yet applied**: no
  consumer of `volume_usd` uses it today, and bounding the published figure with
  it is its own change. Two gaps remain regardless — a market-cap scheduler or a
  rate limiter has no time curve to evaluate, and a slot-activated pool is not
  evaluated at all (none has been observed). Still a large net gain over a NULL,
  which carries no information at all. `price_a_implied` / `price_b_implied` say
  which buckets used the fallback, but they stop at the view: propagating them
  to the API and the dashboard is a product decision that has not been made, so
  do not assume a consumer knows;
- **neither side priced → still NULL.** No fallback onto a later price exists,
  by decision: if we don't know, we don't know;
- it is **not** applied to liquidity or claim amounts. A liquidity add has no
  counter-leg anchoring it, so a trade rate there would be an extrapolation. A
  rate is only used on the flow that produced it.

**Valuability is decided per bucket, not per figure** — `valuation_complete` on
the same view. Volume and the fee figures draw on different amounts, so deciding
figure by figure let them stop being NULL together, and the fee split assumes
they are: its LP share is a subtraction, and would go negative. A side is *required*
when it carries any amount at all, and a required side needs **both** a price
and a scale — an observed price without a `token_metadata` row still yields
`POWER(10, NULL)`. A side carrying nothing is not required, which is what lets a
one-way hour be valued from the side that actually traded.

### The realized fee split (migration 007)

`meteora_damm_v2_pool_hourly_activity` publishes the realized trading fee as a
total plus **three shares that partition it exactly**:

```
fees_usd = lp_fees_usd + protocol_fees_usd + referral_fees_usd
```

They come from the cascade cp-amm applies in `state/fee.rs::split_fees`. The
part worth memorising is that the **referral is taken out of the protocol
share**, not the LP one:

```
protocol_fee_brut = fee_amount × protocol_fee_percent / 100
trading_fee       = fee_amount − protocol_fee_brut   → claiming + compounding
referral_fee      = protocol_fee_brut × referral_fee_percent / 100
protocol_fee      = protocol_fee_brut − referral_fee   ← what the event carries
```

So the LP share is `claiming + compounding`, and ⚠️ **`fees − protocol` is
wrong** — it credits the referral to the liquidity providers. That was the
published figure until migration 007, measured at 0,14 %
to 0,89 % of a pool's fees. The four components summing to the total was never
in question: the emitted `protocol_fee` is already net, so `fee_in_*` in the
cagg double-counts nothing. Only the split was wrong.

The split is computed **once, in SQL**, and read straight through `core`,
the DTOs and the dashboard. It was previously derived in two presentation sites
with a copy of the formula each. Do not re-derive one share from the others —
that is how the defect returns.

`fee_in_a` / `fee_in_b` in the cagg deliberately stay the total of the four
components: that is Meteora's "Trading Fee", the denominator of
`effectiveFeeBps`, and what keeps the three shares additive.

## The `yog-migrate` binary

```bash
cargo run -p yog-persistence --bin yog-migrate
```

Reads `DATABASE_URL_MIGRATE`, connects under the `yog_migrate` role, applies
pending migrations via `Database::run_migrations()`, exits 0. In Docker it
runs once at compose-up; runtime services depend on it via
`service_completed_successfully` so they never start against a half-migrated
schema. It is the **only** path through which DDL flows — the six runtime
roles cannot CREATE or ALTER anything.

Note: the migration suite is embedded at compile time (`sqlx::migrate!`) — a
new `.sql` file requires rebuilding the binary to be picked up.

⚠️ On a fresh, empty database with the TimescaleDB scheduler running,
`yog-migrate bootstrap` (roles, migrations, allowlist) can stop on migration 7
with `tuple concurrently deleted` (or `updated`): 007 drops the hourly swap
aggregate and its job while the scheduler may be running the jobs the earlier
migrations just created. It is intermittent: 5 bootstraps out of 12 on
31 October 2026 with TimescaleDB 2.31.0, always on 007; the three of 10 August
in [`migrations/README.md`](./migrations/README.md) all passed. 007 runs in one
transaction, so it is rolled back whole and 1 to 6 stay applied: run
`bootstrap` again, it resumes at 007. An existing database (a deploy, a dump
restore) is already past 007 and never hits it.

### API keys

```bash
cargo run -p yog-persistence --bin yog-migrate -- create-api-key <client>
cargo run -p yog-persistence --bin yog-migrate -- revoke-api-key <prefix>
cargo run -p yog-persistence --bin yog-migrate -- list-api-keys
```

All three connect with `DATABASE_URL_MIGRATE`: `yog_migrate` owns `api_clients`
and `api_keys` (migration 052) and is the only role that writes them. Every
runtime role reads them, as every table (and `yog-archive` dumps them): what
they hold, a hash and a prefix, opens nothing without the key. `create-api-key` creates the client on its first key — its name 1 to 63 of
`[a-z0-9-]`, since it becomes a metrics label — refuses a revoked client, draws the key from the OS random source (`getrandom`), stores
its SHA-256 and its prefix, and prints the key **once**, alone on stdout: the
logs of `yog-migrate` go to stderr, so `KEY=$(…)` captures the key whole. It is the one subcommand that is not idempotent: each run
issues a new key. `list-api-keys` prints prefixes, clients and dates, never a
key nor a hash. A revocation reaches the api at its ring's next reread, every 10 s, for
the requests that follow; an open live stream is not cut
([`api/README.md`](../api/README.md#authentication)).

## Migrations

Forward-only: committed migrations never change, no `.down.sql`, rollback is a
backup restore. GRANTs live in the migration that creates the object. Full
conventions and the local workflow: [`migrations/README.md`](./migrations/README.md).

The suite before the squash of 5 August 2026, now folded into
`001_baseline.sql` — its numbers are not those of the files: `001` consolidated
v0.1 baseline → `002`–`008` DAMM v2
position-lifecycle and pool-admin event tables → `009` differentiated
retention/compression → `010`–`013` + `017` hourly continuous aggregates →
`014`–`016` + `018` pool properties resolved by yog-context (mints, fee_bps,
fee split) → `019`–`021` analytic VIEWs (hourly activity, current TVL, valued
liquidity) → `022`–`025` the signal engine (the `signals` hypertable +
`yog_signals` role grants, the hourly swap-flow, price-snapshot and hourly
liquidity-flow read VIEWs) → `026`–`027` announcements and the cp-amm fee-config
columns → `028`–`035` the remaining DAMM v2 event tables (protocol fee, the five
reward instructions, split-position) → `036`–`040` the pool-properties
satellites: cp-amm out of `pools` (`036`–`037`), the `needs_refresh`
invalidation flag (`038`), DLMM (`039`), and the pool↔protocol invariant
(`040`). Post-baseline: `002` rebuilds the swap cagg with the two whole-bucket
traded totals and adds `meteora_damm_v2_swap_events_hourly_priced` — the
implied-price rule above; `003` onward follow in [`migrations/`](./migrations/).

### The analytic tables (migration 015)

`yog-analytic` is their only writer, one transaction per cycle and one per TVL measure
(`repositories/analytic.rs`): the closed 5-minute tranches, each protocol's from
its own module — its pools' prices into `analytic_pool_prices_5min`, its swaps
valued by each direction's trusted leg into `analytic_pool_5min` (028, 031); the facts of the open hours, one
row per (pool, hour), summed from those tranches; the protocol aggregate summed
from the facts; the tranches and hours recorded, the hours frozen once closed;
and, apart from the cycle, once per closed hour (a row for the hour means measured), the
protocol TVL, by the rule of `pool_current_tvl`, with its pools unvalued
counted apart, and the part of it held by the pools discovered in each window
(`analytic_protocol_tvl_discovered`, 034: first seen since the window's start point
was last measured, their birth unobserved, counted among the pools of
`pool_current_tvl`; one row per window, 0 included). A tranche is valued once
and a frozen hour never written again, whatever range the cycle was handed:
the transaction locks `analytic_hours` against any other writer, reads its
progress, and `CycleWrite::without_written` (`core`) takes out what is done —
the guard is written once, not in each protocol's query.
`tests/analytic_writer.rs` runs it under `yog_analytic` and holds the facts and
the aggregate equal to `meteora_damm_v2_pool_hourly_activity` on closed hours
where the pool and the market agree; `tests/analytic_prices.rs` holds the price
rule (`crates/analytic/README.md`, *The price of a token in a pool*).

The cycle also writes what no sum of hours gives (029): the pools born per
protocol and hour, from each protocol's `initialize_pool` events, in their own
table so an hour of births without a swap still counts; and, at each freeze, for
every window ending at each hour frozen, the distinct active pools per protocol
(`analytic_protocol_periods`, one row per protocol, window and hour, 0 included,
so a missing row means a window never counted) and the tokens
(`analytic_token_periods`, replaced at each freeze, their volume rounded to
6 decimals so the page cursor, a `Decimal`, holds it exactly). Both group per
pool before counting: a `COUNT(DISTINCT)` sorts every pool-hour, and spills. The
tokens are written by `yog_replace_token_periods` (054), `SECURITY DEFINER`, the only
right `yog_analytic` holds on them: built in parallel in an `UNLOGGED` work table,
then only the rows that changed written, about 2 % of them; a `DELETE`, not a
swap of tables nor a `TRUNCATE`, whose lock would wait behind `pg_dump`. Their hour
is the last frozen one of `analytic_hours`, read with them in one statement, which
a freeze cannot split.
`repositories/protocol_activity.rs` reads the frozen hours every measure is read over, and
`token_activity.rs` the tokens; `tests/overview_periods.rs` and `tests/protocol_activity.rs`
hold the rules. The last hour has no aggregate: through the last tranche written, its swaps,
tokens, distinct pools and rotation-run split are read from `analytic_pool_5min` (047 opens it
to `yog_api`), its moves and claims from their facts by `timestamp`, its births from the raw
`initialize_pool` events, its position changes from the raw position events through
`meteora_damm_v2_position_changes_every` (048), which counts them by any step — the hour
yog-analytic writes calls it at an hour. `tests/last_hour.rs` holds them, and the new series of
the frozen hours (claims summed by bucket of their facts, position changes by bucket of their
hours, a bucket without any hour written left out). 030
deletes the protocol TVL of the hours before the first complete one, so its first
row is the floor a TVL variation starts from; 034 deletes the whole series measured
before a side without a price counted 0, which the past reserves it lacks could not
measure again.

The DAMM v2 tranches are those of `meteora_damm_v2_swap_events_5min` (021, recreated by 031),
refreshed every 5 minutes up to 10 minutes ago and read in real time past that.
One statement per tranche (`meteora_damm_v2_tranche.sql`) prices each pool's
tokens — the rate the tranche traded at, from the aggregate's `traded_a` and
`traded_b`, the market prices through `yog_price_asof` once per mint — and values
each direction's gross trusted leg through `yog_moved_amount_usd` (025): both read
one snapshot of the aggregate, which carries the buys' input fees in B beside the
B fees of both directions.
Only the liquidity and claims tranches below also read a market price, to cap the last bounded
one or to price a reward outside its pool, and no
view a binary reads values a swap by the hour
(`tests/analytic_prices.rs`): the hourly priced view (023) is left to the
activity view alone. The two 5-minute tables are kept 7 days, as the raw swaps.

031 recreates that aggregate with the buys' B fees. 032, outside a transaction,
materialises it over every raw swap: its policy refreshes 6 days only, and older
tranches, under its watermark yet never materialised, would read empty. 033 gives
it back its policies, then empties every table valued at the pool's mid price, and
the protocol periods, written once at each freeze, that the hours frozen again write
anew. It keeps the writer's floor: its first hour, no earlier than the hour after
the aggregate's first, read once materialised — a raw chunk dropped since takes
nothing from it — and none without it (`tests/analytic_rebuild.rs`).
⚠️ A swap written into a tranche already valued — it is then more than 10 minutes
late — is missing from the facts for good.

**The liquidity (035).** After a tranche's swaps, a second statement
(`meteora_damm_v2_liquidity_tranche.sql`) reads its raw liquidity moves and its pools'
creations (`initialize_pool`, kind `create`) and writes each one into
`analytic_liquidity_moves`, valued once, a token without a market price counting 0: at the
pool's prices of the tranche when it swapped; without a swap, the anchor at its market price and the other
token at the lower of its market and the pool's last bounded price; without a last
price, `amount_usd` stays `NULL`, the move counted unvalued. Never at a market price
alone, nor at the pool's mid price. `analytic_protocol_liquidity_hourly` sums them per
protocol and hour, one row per hour written, zero included, and none before the first
hour whose tranches were all valued with their moves: its first row is when the
liquidity started being measured, which the reads take as its coverage. 043 gives each move its
`lock`, read in the lock events of its transaction on its position (same signature, instant, pool
and position; a creation, which has none, on its pool). The moves are
kept 31 days, a day past the longest window: a chunk is dropped whole; `tests/analytic_liquidity.rs` holds the price rule and
the start.

**The claims (042).** The pools' prices a move is valued at are a SQL function,
`meteora_damm_v2_tranche_pool_prices(tranche, width, pools)`: each statement passes its own
pools, and the anchor counts them with the tranche's swaps; a move and a claim of fees are worth
their two amounts at those prices through one function, `yog_pool_amounts_usd`. A third statement
(`meteora_damm_v2_claims_tranche.sql`) reads the tranche's claims of fees and rewards and writes
each one, valued once, into `analytic_position_fee_claims` and `analytic_reward_claims`, kept 31
days as the moves; `analytic_tranches.claims` marks the tranches written with them, the first
being the claims' coverage. `claim_totals.rs` reads their totals over the frozen period on the
rows themselves — the distinct owners do not add up by hour. `tests/analytic_claims.rs` holds
the price rules, the totals and the coverage.

**The first deposits (059).** Right after the moves, its own statement
(`meteora_damm_v2_first_deposits_tranche.sql`) writes the first `add` of each position the
tranche saw into `analytic_position_first_deposits`, with the value its move was just written
with, kept 31 days; `analytic_tranches.first_deposits` marks the tranches written with them.
`position_first_deposits.rs` reads the count, the valued ones, the mean and the median on the
rows — a median does not add up by hour. `tests/analytic_first_deposits.rs` holds one case per
rule, the totals and the coverage.

**The pools' births (060).** When the cycle freezes its hours, `meteora_damm_v2_pool_births`
writes each DAMM v2 pool born in them into `analytic_pool_births`, once, kept 31 days: its
creator and the locks its creation transaction put on it — the kind, the share locked, the
vesting's time to its last release. The same function reads the last hour from the raw events.
`pool_creations/locks.rs` reads the kinds and their medians on the rows, `pool_creations/creators.rs`
the creators by page; `tests/analytic_pool_births.rs` and `tests/pool_creations.rs` hold the rules.

**The positions' life cycle (044).** Each cycle rewrites its hours of
`analytic_protocol_position_changes_hourly` whole, zero included: one count per position event
— opened, vesting and permanent locks, splits, closed. The raw position events are kept without
limit, and 044 filled every hour since the first. `position_change_counts.rs` sums them over the
frozen period; `liquidity_moves.rs` counts the distinct owners of the period's moves on the
rows, which no sum of hours gives (`tests/position_change_counts.rs`, `tests/liquidity_moves.rs`).

**Read by scope.** One repository per produced resource (`swap_activity.rs`, `pool_creations.rs`, `liquidity_moves.rs`, `claim_totals.rs`, `position_first_deposits.rs`, `position_change_counts.rs`, `protocol_tvl.rs`, `discovered_tvl.rs`) reads the same tables for the routes under
the rules of `crates/api/README.md`: one static query per resource and cut, the protocol
(`$n::TEXT IS NULL OR protocol = $n`) or the pool in the `WHERE`, so every one stays
checked at compile time. The swaps by pool read `analytic_pool_hourly`, which 037 opens to
`yog_api`, read only; 037 also indexes the liquidity moves by pool. The liquidity moves of a
protocol or a pool page by a key of their order — amount or instant, then signature and
`event_index` — forward only. The TVL's change pairs each protocol's last reading with the one
exactly a window before it, only when the last is the hour asked, and with the discovered part
at the last. The tests of the same names hold the scopes, the days, the TVL's last reading and
its change, and the pages.

**The on-chain events.** `swap_event.rs`, `liquidity_change_event.rs` and
`pool_creation_event.rs` read each protocol's event table — the cross-protocol views hold
neither `event_index` nor the protocol's columns — into the protocol's own event type. A page
is keyed on `(timestamp, signature, event_index)`, newest first. The swaps read it in two
steps: the instant of the `limit+1`-th row by the index of `timestamp`, then only the rows
from that instant on, sorted on the whole key; in one step the tie-break sorts every swap of
the window. `position_change_event.rs` (five tables), `reward_change_event.rs` (six) and
`pool_change_event.rs` (two) merge their tables into one list in two steps: a page of keys,
each table cut to `limit + 1` by its index on the instant before the `UNION ALL` is sorted,
then each table's rows by `id`, put back in the order of the keys — the database's order, its
collation's, never a sort in Rust. The key and the reordering are `helper/event_page.rs`'s;
each repository keeps its SQL. `position_fee_claim_event.rs`,
`protocol_fee_claim_event.rs` and `reward_claim_event.rs` read one table each. The tests of
the same names, under `tests/`, hold the scopes, the window and the pages through shared
instants.

**The same events, read live.** Each of these repositories but `swap_event.rs` also implements
`LiveEventFeed` for `/api/live`, in its `live.rs`: table by table, never merged, since an id
is unique in its table only — a `match` with one line per table, each calling that table's
pair of reads. Per table, `max(id)` and the rows past an id, by id, both bounded to the last
`lookback` on `timestamp` — the bound that keeps them on the recent, uncompressed chunk, an
index-only scan of its `(id, timestamp)` key. Each read selects the same columns as the
collection's page; `helper/live_records.rs` keeps a row that does not decode with its id.
`tests/live_events.rs` plays one check on all 18 DAMM v2 tables: an event inserted after
another but stamped before still comes, the stale one does not, and the batch is cut by id.

**The announcements.** `announcement.rs` reads the list of every announcement
(`list_entries`), whose status — upcoming, open or closed at the
request's instant — is computed once, in a subquery, that both the `?status=` filter and the
item read. The table is the operator's handful of rows, ordered by `(starts_at, id)`, with no index
beyond its primary key. `tests/announcement_entries.rs` holds the bounds of each status, the
filter and the pages.

**The catalog (038).** The business routes page the registry live: `pool.rs` reads a page of
addresses per scope, then their entries whole — the tokens' metadata, `pool_current_state`
and `pool_current_tvl` joined on those rows only, the view otherwise valuing every pool
before the cut. The tokens read their latest price through `token_last_price`, written by
the same statement as `token_prices`, and fetch its row by key. 038 indexes a protocol's
pools, a token's on either side, and the tokens newest first, and opens `token_last_price`
to `yog_api`, read only. `tests/pool_entries.rs`, `tests/token_entries.rs` and
`tests/token_prices.rs` hold the scopes, the pages and the window.

**The rotation runs (036, renamed by 039).** The tranche statement also writes each tranche's `rotation`, from the
raw swaps. A third statement (`meteora_damm_v2_rotation_runs.sql`), after the tranches, draws the
marked tranches of the pools marked lately into `analytic_rotation_runs`: the rows not `settled` are
deleted and written again every cycle, a settled one written once with its hours into
`analytic_rotation_run_hours` (`ON DELETE CASCADE` from its rotation run). Both are kept without limit;
`analytic_tranches.rotations` says from which tranche the rotation runs are measured.
`tests/analytic_rotation_runs.rs` holds the rotation, the two thresholds and the settling.
`rotation_runs.rs` reads them for the routes: the runs started in a period through the last
tranche written (`analytic_tranches`), listed by volume — rounded as the cursor holds it — or
by start, each named by its pool's token symbols (`LEFT JOIN`: a pool without metadata stays
listed), and summed with their distinct pools, those in progress and their median and p90
duration (`percentile_cont`); the protocol's volume by frozen hour, the hours of
`analytic_protocol_hourly` as `swaps/series?interval=1h`, split by `analytic_rotation_run_hours` summed per
hour from the runs' first whole hour: an hour without a run is 0 in runs, one before it unsplit;
by 6 or 24 hours the same, a slice split only whole.
`tests/rotation_runs.rs` holds the period, both orders, the symbols, the totals, the split bars
and the coverage.

**The LPs' fee split (055).** The tranche statement also writes `claiming_fees_usd` and
`compounding_fees_usd`, from the raw swaps; the hourly upserts and `swap_activity.rs` sum them only
where every row with LP fees has them (`NULL` on the rows written before 055, never backfilled), an
hour or a tranche without a fact at 0. `tests/lp_fee_split.rs` holds the writes and the ten reads.

Still reading market prices outside the table: the liquidity
(`meteora_damm_v2_pool_hourly_liquidity_flow`,
`meteora_damm_v2_liquidity_events_valued`) and the TVL (`pool_current_tvl`).

`yog_analytic` reads through explicit grants (015, 021, the raw swaps in 028, and
the `initialize_pool` events in 029).
⚠️ An aggregate is granted as well as any view over it: TimescaleDB checks a
continuous aggregate as the reader, not as the owner of the view on top.

### A refresh policy must stay inside its retention policy

The continuous aggregates each sit on a raw hypertable with a retention:
7 days for the swaps under the hourly and the 5-minute aggregates
(`014_swap_raw_sized_to_its_readers.sql`, which also cuts them into 1-day
chunks, each compressed a day after it closes), 30 days for the three others. The relation between the two policies is a
**rule, not a preference**:

```
start_offset  <  drop_after
```

`drop_chunks` logs an invalidation over the range it removes, and a refresh is
invalidation-driven — so a refresh window that reaches past the retention
recomputes a range whose raw rows are gone and writes back nothing, **deleting**
the materialized buckets. The retention never touches the aggregate; the refresh
does. Migration `008` moved the four policies to `29 days` for that reason, and
the swaps' moved again to `6 days` with their retention; the values per table,
the measurement, and why chunk geometry does not save you, are in
[`migrations/README.md`](./migrations/README.md).

☠️ **The rule does not close the hole, it only closes the policy.** A refresh
someone types is not constrained by it: on a database where retention has
already dropped chunks, `refresh_continuous_aggregate(cagg, NULL, NULL)`
processes every accumulated invalidation at once and deletes the history —
measured at **2160 buckets → 779** on a database with 008 applied. Before
retention has ever dropped a chunk the same command is harmless and is the right
way to capture a backlog. Both sides, and how to tell which one you are on, are
in [`migrations/README.md`](./migrations/README.md).

Three integration tests hold the line (`tests/cagg_retention.rs`): one reads the
pairs out of the TimescaleDB catalog and asserts the inequality, one reproduces
the destruction the inequality prevents, and one pins the destruction that
survives it — asserting a loss, so the warning above stays falsifiable. Adding an
aggregate means adding its refresh policy; the first test counts the
aggregates separately from the join, so one that never declares a policy fails
loudly instead of silently opting out. A source hypertable with **no** retention
policy is fine and exempt (`signals` is the precedent): nothing clears its rows,
so no offset can reach a cleared range.

### Pool-properties satellites, and the invariant that ties them to `pools`

A satellite table holds the properties that exist for **one** protocol only, so
`pools` stays the cross-protocol registry it was in `001`. Two exist today —
`meteora_damm_v2_pool_properties` (`001_baseline.sql` §8) and `meteora_dlmm_pool_properties`
(§9) — one row per pool, primary-keyed on `pool_address`, owned by
`yog-context`.

The baseline (§2's `UNIQUE (pool_address, protocol)`, the composite FKs of §4, §8, §9) writes into the schema a rule that had lived only in application
discipline: **a row hanging off `pools` cannot carry a protocol the registry
disagrees with**. It covers both satellites and `pool_current_state`, which has
duplicated `pools.protocol` in its own column since `001`.

For a satellite the protocol is a constant of the table, so two lines go in its
`CREATE TABLE`:

```sql
protocol TEXT NOT NULL GENERATED ALWAYS AS ('<the protocol>') STORED,
FOREIGN KEY (pool_address, protocol)
    REFERENCES pools (pool_address, protocol) ON DELETE CASCADE
```

— the composite FK **instead of** the single-column one. The generated column
needs no `CHECK` (the constant is the check), no `UPDATE` back-fill, and no
change to any `INSERT`: Postgres refuses to let a writer name it at all. On an
existing table, note that `ADD COLUMN … GENERATED … STORED` rewrites it under
`ACCESS EXCLUSIVE` — free at these row counts, worth sizing at scale. Where the
protocol is real per-row data rather than a constant (`pool_current_state`),
there is no column to add: the FK swap alone.

**This is defence in depth, not a hole being plugged.** The live write paths
already agree with the registry — the resolvers reject a foreign payload, the
`yog-context` worker skips a pool whose decoded account disagrees with the
queue's protocol, and the indexer hands `discover_pool` and the state upsert the
same `Self::PROTOCOL`. What the constraint adds is survival: those guards sit in
loops and call sequences no compiler protects, and hold only for today's
callers. See `tests/pool_properties.rs`.

**The price range and the permanent lock (056).** The cp-amm satellite also holds the
account's `sqrt_min_price`, `sqrt_max_price`, `sqrt_price` (at the read), `collect_fee_mode`
and `permanent_lock_liquidity`, all `NUMERIC(39,0)` but the mode, `NULL` for an account too short to hold them. The
unresolved queue does not wait for them — it would requeue such an account forever — so the
migration flags every DAMM v2 pool `needs_refresh` once, and a permanent lock flags its pool
for the next read.

**The resolution queues read `pools` alone (061).** Both resolvers find their pools by a NULL
registry column or `needs_refresh`, through the partial index `pools_unresolved_by_protocol_first_seen`,
whose predicate is their filter word for word — `tests/pool_properties.rs` reads both plans. The
satellite stays out: `fee_bps` is written only after a satellite write succeeds, and a migration
that adds a satellite column raises `needs_refresh`. 061 flags, once, any pool only its satellite
still kept queued.

**A fee curve the satellite cannot hold, on write and on read.** The six curve columns are
written or dropped as a unit: a `u64` past `BIGINT` stores the curve NULL and `set_pool_account`
returns the field (`FieldOutOfRange`) for `yog-context` to count, rather than failing the write and
keeping the pool queued. On read, `find_by_pool` tells six NULL columns — no curve stored — from a
corrupt row: a value outside its domain type or a partly NULL curve comes back as
`fee_scheduler_dropped` (`FeeSchedulerDrop`), with `fee_scheduler` empty, for `yog-api` to count.
This crate counts nothing: it has no exporter.

**The pool's unit and the locked liquidity (057).** `pool_activation_type`, the unit of every point of a
pool (0 slot, 1 timestamp), read for every pool — the scheduler's `activation_type` is kept with a fee
curve only — and every DAMM v2 pool flagged once more. `yog_damm_v2_liquidity_amounts` is cp-amm's
concentrated amounts of L; `yog_damm_v2_pool_locked_liquidity(at)` gives, per pool holding locked
liquidity, its permanent and vesting L and what one L is worth on each side. Both run as their caller:
`yog_analytic` holds SELECT on what they read. `analytic_protocol_tvl` gains the locked figures;
`analytic_tvl_by_token` and `analytic_vesting_unlocks` keep the last reading only. The function reads its
tables whole and joins them by hash (062: `enable_nestloop` and `enable_mergejoin` off, set on the
function): the planner expects far fewer locked pools than it finds, and fetched each one from every
table past the reading's `statement_timeout`. Its cost grows with `pools`, no longer with the locked
pools alone. A function carrying settings is never inlined: its caller's `EXPLAIN` shows a Function
Scan, and its own plan shows only through `auto_explain` (`log_nested_statements`). ⚠️ A `CREATE OR
REPLACE FUNCTION` that does not repeat both settings drops them; `tests/locked_liquidity.rs` then fails.

**The first vesting observed (058).** `analytic_protocol_tvl.vesting_covered_since`, written with each locked
reading: the vestings locked before it are out of reach, and `tvl` says so. Read by `PgProtocolTvlRepository`,
beside the locked figures; `PgTokenTvlRepository` and `PgVestingUnlockRepository` read the two last-reading
tables, each with its reading in the same statement.

## `setup_roles.sql`

Provisioning script applied as the admin role, by
`yog-migrate -- setup-roles`. Creates the seven roles, transfers `public`
schema ownership to `yog_migrate`, and sets `ALTER DEFAULT PRIVILEGES FOR ROLE
yog_migrate` so tables created by future migrations inherit the right `SELECT`
grants automatically. It contains no table-specific GRANTs — those live in the
migrations. The role → rights → process mapping is documented in
[`crates/README.md`](../README.md#database-roles).

**`yog_archive` reads schema by schema.** `pg_dump` reads every schema,
TimescaleDB's chunks and catalog included. At every run the file grants `USAGE`
and `SELECT` where they are missing — a rerun writes no catalog row, so it
cannot collide with a compression job — and sets default privileges on what
`yog_migrate` creates in `public`; TimescaleDB passes a hypertable's or an
aggregate's grants on to its internal tables and chunks, compressed ones
included. No role is a member of `pg_read_all_data`, which also reads
`pg_authid`, every role's password hash: the file revokes the membership, from
whichever grantor, and fails if one remains. ⚠️ An object `yog_migrate` did not
create — a schema added by hand, a table of an extension update — fails the next
dump, which the archiver's heartbeat reports, until the file runs again.
`tests/archive_role.rs` applies the file as production meets it, then creates a
compressed hypertable, an aggregate and late chunks, and reads them all.

**`yog_migrate` gives up on a lock after 3 s.** The role owns every compression,
retention and refresh job. `pg_dump` holds a read lock on every chunk until it
ends; a compression asking for its exclusive lock on one waits behind it, and
every later read of that chunk, even one that needs no row of it, queues behind
the request. Bounded, the chunk gives up and stays as it was, at the cost of its
whole copy: the exclusive lock comes after it. A run that compressed nothing fails
and the scheduler retries it (first at about 1 h for a compression, 5 min for a
retention). ⚠️ A run that compressed another chunk ends as a success, and the skipped
one waits for the next run, up to 12 h. Any read over 3 s on the chunk has the same
effect as a dump. A refresh takes no lock a dump holds. `connect_for_provisioning` sets
`lock_timeout` back to 0 as a startup parameter: a migration waits for its lock.
⚠️ `cargo sqlx migrate run` does not, and inherits the 3 s.
`tests/provisioning_lock_timeout.rs` holds both, and that a rerun writes nothing.

**Two scopes, one file, and it is idempotent.** Roles are cluster-wide;
everything else is per-database. That asymmetry used to make the script
un-rerunnable — bootstrapping a second database of the same cluster aborted on
`role "yog_migrate" already exists` *before* reaching the per-database half that
was the point of running it. The `CREATE ROLE`s now sit behind a guarded `DO`
block, so re-running is a no-op and a new database of an existing cluster gets
its privileges without touching the roles.

The guard also means a rerun **never resets an existing role's password** — it
must not silently push a production credential back to `CHANGE_ME_…`. Verified
by comparing `pg_authid.rolpassword` before and after a rerun, with a mutation
control proving the comparison distinguishes two hashes.

⚠️ *Not* by logging in, and the reason is a trap worth knowing: the compose
`pg_hba.conf` is `trust` for `local` and `127.0.0.1/32`, `scram-sha-256` for
everything else. A check run through `docker exec … psql` therefore matches the
trust lines and succeeds **with any password, including a deliberately wrong
one** — while the same check from the host over `:5433` authenticates normally.
The first version of this verification connected from inside the container and
was green in both directions; only the negative control exposed it.

### What `PUBLIC` holds, taken back — and re-taken after an extension update

Two rights reach every role through `PUBLIC`, and both let a role the matrix
calls read-only write: `EXECUTE` on TimescaleDB's job API (`add_job`,
`alter_job`, `delete_job`, `run_job` — measured: `add_job` succeeded under
`yog_api` and `yog_archive`, every second, on `pg_sleep`), and `TEMP` on the
database. The script revokes both. A job runs with its owner's rights, so the
exposure was bounded, but a scheduled job persists past a password change and
holds the workers that compress, drop and materialise. The migrations are
unaffected: the `add_*_policy` functions do not go through `add_job` — measured
by a `bootstrap` under `yog_migrate`, which created its 29 policy jobs with
`add_job` revoked. `tests/runtime_role_writes.rs` proves each refusal under
every runtime role.

⚠️ **`ALTER EXTENSION timescaledb UPDATE` can hand a right back.** An update
script that recreates a function recreates its ACL too. Measured on 28 September
2026, going from 2.27.1 to 2.30.1 on Postgres 16 and 18: `alter_job` gains an
argument, is recreated, and is executable by `PUBLIC` again; the other three
keep the revoke. So after every extension update, re-run the script — it is
idempotent — and check:

```bash
DATABASE_URL_ADMIN=… cargo run -p yog-persistence --bin yog-migrate -- setup-roles
psql <admin-url> -Atc "SELECT proname FROM pg_proc
  WHERE proname IN ('add_job','alter_job','delete_job','run_job')
    AND has_function_privilege('yog_api', oid, 'EXECUTE')"   # must print nothing
```

### The privilege matrix is tested

`tests/privileges.rs` declares the intended privilege surface by hand and asserts
it against what the migrations actually produce — in **both** directions, at
table and at column level, so a forgotten GRANT and an unintended one both fail.
It reads every grant the owner made to anyone else — the runtime roles,
`PUBLIC`, any role added later — with no list of roles to forget one from:
`yog_archive` has no line, so anything granted to it fails. It covers the tables
and views of `public` and their columns, **not** sequences, functions or
materialized views. **Adding a table means adding its line**; the failure prints
the exact `GRANT`/`REVOKE` for whatever disagrees.

Read that failure as a question — *is the migration wrong, or the matrix?* —
before editing either. Pasting the missing line to go green is how a gap
survived a month: `yog_indexer` lost the rights it needed when the
fee-shape columns moved to a satellite (now baseline §8), and every write it attempted failed with
`permission denied` under its real role, silently, because the writes are
skip-and-log and the tests run as the owner.

Scope: **explicit grants only**. The default privileges above do not reproduce in
a `sqlx::test` database — that file is not a migration, and `ALTER DEFAULT
PRIVILEGES FOR ROLE yog_migrate` only covers objects *created by* `yog_migrate`,
while tests apply migrations as the connecting user. The module doc spells out
what that leaves uncovered.

## Backup and restore

A logical dump (`pg_dump -Fc`) restores to an identical database, and the
sequence below is how. In production the dumps come from `yog-archive`
([`crates/archive`](../archive/README.md)), every six hours, under the
read-only `yog_archive` role; each one names in its key the TimescaleDB
version it restores into. It was proven on 23 September 2026 against the dev
database (1117 MB, 21 hypertables, 4 continuous aggregates, 31 jobs): the
restored copy matched the source on every table's row count, every aggregate's
row count, the chunks, the jobs, the compression settings and the migration
checksums. A deleted row in the copy made the comparison fail by name, so the
check can fail. The dump took 15 s and weighed 164 MB; the restore took 65 s.

### The `backup` module

What `yog-archive` runs lives here, because it is knowledge of this database:
the server's versions (`PgServerInfo`), how `pg_dump` must be called and
whether its major matches the server's (`PgTools`), and what `pg_restore`
checks (`ReadabilityCheck`). It is the crate's **second way of reaching
Postgres**: everything else goes through a `sqlx` pool, a dump goes through the
client programs run as subprocesses, which must be installed where the caller
runs (the `yog-archive` image carries them).

The public surface shows no process. A dump is a `DumpStream` read chunk by chunk;
**dropping it kills `pg_dump`**, which is how a caller gives up on one and why
no path can leave one running (`dropping_a_dump_kills_pg_dump`, seen failing
with `kill_on_drop` removed). What each `BackupError` means for a run is the
caller's decision.

### What a dump does not carry

- **The roles, and their passwords.** Roles belong to the Postgres cluster,
  not to the database, so `pg_dump` never writes them. The privileges on each
  table *are* in the dump, and they only apply if the roles already exist.
  So `setup-roles` runs first. It creates the roles with their `CHANGE_ME_…`
  passwords, which is why the real ones are set **immediately after**, before
  anything else runs (see [`setup_roles.sql`](#setup_rolessql) for why a rerun
  never does it).
- **Nothing about versions.** The target must run the **same Postgres major
  and the same TimescaleDB version** as the source, and `pg_dump` and
  `pg_restore` must be the server's major (a 14 client refuses a 16 server).
  ⚠️ A floating image *tag* does not pin that: `timescale/timescaledb:latest-pg18`
  fixes the Postgres major only, and a later pull can bring a newer
  TimescaleDB. Record the source's version next to every dump —
  `SELECT extversion FROM pg_extension WHERE extname = 'timescaledb'` — and
  start the target from that exact version (a versioned tag such as
  `2.31.0-pg18`, or the image digest). The proof above used the source's image
  by its ID, not by its tag.

### The sequence

On a fresh Postgres from the same image, whose init script has already created
the database and the `timescaledb` extension:

```bash
# 1. the roles, which the dump does not carry
DATABASE_URL_ADMIN=postgresql://<admin>@<target>/yog_sothoth \
  cargo run -p yog-persistence --bin yog-migrate -- setup-roles

# 1b. their real passwords, at once: until then the target accepts the
#     published CHANGE_ME_… ones. One per role, matching the DATABASE_URL_*.
#     `\password` prompts and sends only a hash: the password stays out of
#     the shell history, the process list and the server log, where an
#     `ALTER ROLE … PASSWORD '…'` on the command line would leave it.
psql <target-admin-url>
  \password yog_migrate      -- … and yog_indexer, yog_api, yog_context, yog_signals, yog_archive, yog_analytic

# 2. TimescaleDB's restore mode — it stops the background workers
psql <target-admin-url> -c "SELECT timescaledb_pre_restore();"

# 3. the data, as the admin role
pg_restore -d <target-admin-url> <file>.dump

# 4. back to normal — this restarts the background workers
psql <target-admin-url> -c "SELECT timescaledb_post_restore();"

# 5. the migration state came with the dump: this must apply nothing
DATABASE_URL_MIGRATE=postgresql://yog_migrate:<password>@<target>/yog_sothoth \
  cargo run -p yog-persistence --bin yog-migrate -- migrate
```

Then the daemons — outside production, only once the API keys are emptied
(see [*A copy restored outside production*](#a-copy-restored-outside-production)).
Step 3 prints nothing on success:
`CREATE EXTENSION IF NOT EXISTS` absorbs the extension the image already
installed, and `public` already belongs to `yog_migrate` by step 1.

`pg_dump` prints one warning that is not an error: *"there are circular
foreign-key constraints on this table: continuous_agg"*. It concerns
TimescaleDB's own catalog, and it is about `--data-only` dumps, which this is
not.

### ⚠️ The scheduler runs everything the moment step 4 returns

`timescaledb_post_restore()` restarts the job scheduler, and every job whose
schedule is overdue runs within seconds: compression, the aggregates' refresh,
**and retention**. Restoring an old dump therefore drops, at once, every chunk
that has aged past its retention window since the dump was taken. That is the
policy doing its job, not the restore losing data. But it makes a copy differ
from its source within seconds.

Measured on the first attempt: the dev database, whose scheduler never runs
(`docker-compose.yml` sets `max_background_workers = 0`), still held chunks
older than the 30-day retention. The restored copy lost them within seconds of
step 4: 3 chunks and 3,096 rows of swaps, one chunk each of the liquidity and
fee-claim events, and one bucket of the hourly swaps aggregate.

So **verify a restore with the scheduler off** — start the target with
`-c timescaledb.max_background_workers=0`, compare, then restart it with the
production value. Comparing with it on measures the policies, not the restore.

### Verifying a restore

Compare the target against the source, not against expectations:

- row counts of every table in `public` and of every continuous aggregate, and
  the definitions in `timescaledb_information.{hypertables,continuous_aggregates,compression_settings}`,
  `_sqlx_migrations` (version and checksum), and `timescaledb_information.jobs`
  — identical, line for line. For the jobs, compare what defines them
  (`proc_name`, `hypertable_name`, `schedule_interval`, `config`), not what
  records their runs (`next_start` and the `job_stats` columns), which a source
  whose jobs have run cannot share with a fresh copy;
- for a source that is still being written, both sides must describe **the same
  instant**: hold a `REPEATABLE READ` transaction open on the source, take its
  `pg_export_snapshot()`, count inside that transaction, and dump that same
  instant with `pg_dump --snapshot=<id>`;
- step 5 applying nothing;
- a runtime role reading what it should, and being refused a write it should
  not make (`yog_api`: `SELECT` works, `INSERT INTO signals` is refused). This
  proves the privileges followed. It proves nothing about passwords when run
  through `docker exec … psql`, for the reason given under
  [`setup_roles.sql`](#setup_rolessql).

### A copy restored outside production

A dump of production carries the API's clients and their keys: names,
prefixes, hashes, dates. The privacy page promises them erased on request, and
kept no longer than the backups. So a copy restored anywhere else empties both
tables — the keys first, `api_keys.client_id` has no `ON DELETE` — once
verified, before the daemons start or anyone reads it:

```bash
psql postgresql://yog_migrate:<password>@<target>/yog_sothoth \
  -c "DELETE FROM api_keys; DELETE FROM api_clients;"
```

The copy then holds no key: create its own with `create-api-key`. Delete the
dump file once the copy is restored: it carries the same rows.

### Moving to a new Postgres major, or a new TimescaleDB

A dump restores only into the same Postgres major **and** the same TimescaleDB
version, so data does not cross an image change on its own. Pointing compose at
a new image and a new volume starts an **empty** database, silently: the
bootstrap creates a fresh schema, the daemons run, and the history stays behind
in the old volume. Move it first:

1. **TimescaleDB first, on the old major.** Restart the old volume on the image
   that has the *new* TimescaleDB and the *old* Postgres
   (`timescale/timescaledb:<new>-pg<old>`, same mount point), then, as the first
   statement of a fresh session:
   `psql -X <admin-url> -c "ALTER EXTENSION timescaledb UPDATE"`, then
   `yog-migrate -- setup-roles`: the update can give `PUBLIC` back a right the
   script revoked (see [`setup_roles.sql`](#what-public-holds-taken-back--and-re-taken-after-an-extension-update)).
2. **Dump it with the new major's `pg_dump`.** A newer client reads an older
   server, and the reverse is refused.
3. **Restore into the new image**, on a new volume, with
   [the sequence](#the-sequence) above, and verify it as
   [above](#verifying-a-restore).

Measured on 25 September 2026, going from 2.27.1-pg16 to 2.30.1-pg18 on a copy
seeded with dev data (7231 pools, 476k prices, 52k swaps, a compressed chunk,
two materialised aggregates):
- step 1 left all 163 comparison lines unchanged;
- after steps 2 and 3, the pg18 target matched the original pg16 source on all
  163 lines, and step 5 of the sequence applied nothing.

⚠️ **The Postgres 18 images moved their data directory.** It is now
`/var/lib/postgresql/18/docker`, under a volume declared on
`/var/lib/postgresql`. A volume mounted at the old `/var/lib/postgresql/data`
makes the container refuse to start ("in 18+, these Docker images are
configured to store database data in a …"). Hence the new mount point and the
new volume (`timescaledb_pg18`) in `docker-compose.yml`, which also leaves the
pg16 volume untouched for step 1.

### Updating TimescaleDB in place, on the same Postgres major

The image tag moves in both compose files, and the version that carries it
deploys as usual. The new image also ships the previous TimescaleDB libraries,
so Postgres restarts on it with the extension unchanged; the update itself is
done by hand, in this order:

1. **Pause every job before the deploy**:
   `SELECT alter_job(job_id, scheduled => false) FROM timescaledb_information.jobs`.
   The new image can also move the Postgres minor, and the old library then
   fails every job the scheduler runs until the update. Measured on
   23 November 2026 (2.32.0 → 2.32.1, Postgres 18.6 → 18.7). Every job must
   be scheduled first: step 6 resumes them all.
2. **Wait for yog-archive's startup dump** to end in `archived`: it is the last
   dump of the old version, and the only one that restores into it.
3. **Update the extension**, alone in a fresh session, with no `pg_dump`
   running (it would hold the update behind its locks, and everything behind
   the update):
   `PGOPTIONS='-c lock_timeout=30s' psql -X <admin-url> -c "ALTER EXTENSION timescaledb UPDATE"`.
   Any statement before it in the session — a `SET lock_timeout` included —
   loads the old library, and the update is refused.
4. **Restart every daemon but yog-archive**, at once. A connection opened before
   the update keeps the old library loaded, and every TimescaleDB query on it
   fails with `"timescaledb" already loaded with a different version`. Measured on
   21 October 2026 (2.30.1 → 2.30.2): yog-indexer, yog-signals and
   yog-analytic failed their heartbeats until restarted.
5. **Re-run `yog-migrate bootstrap`** (it applies `setup_roles.sql`), and check
   that `PUBLIC` took nothing back ([above](#what-public-holds-taken-back--and-re-taken-after-an-extension-update)).
6. **Resume the jobs** (`scheduled => true`), and wait until none is running:
   the overdue ones start at once, and a compression must not cross the dump
   of step 8.
7. **Update every other database that holds the extension**, `postgres` and
   `template1` included, in production as locally: the same command against
   each, each in its own fresh session, then read `extversion` in every
   database of the cluster. The image creates the extension in both at
   `initdb`, and nothing updates them afterwards. `CREATE DATABASE` copies
   `template1`: left behind, it starts every new database on the old version,
   `sqlx::test`'s throwaway databases included.
8. **Restart yog-archive** last: its startup dump, the first of the new version,
   starts once nothing is left to change.

There is no way back afterwards: the previous image lacks the new library, so
the previous version of the stack can no longer load the extension.

## SQLx offline cache

The crate uses `sqlx::query!` macros verified against the live schema at
compile time. The verified cache is committed under
`crates/persistence/.sqlx/`, which lets the workspace build everywhere with
`SQLX_OFFLINE=true`.

**After modifying any `sqlx::query!` call**, regenerate the cache before
committing — CI runs `cargo sqlx prepare --check` against a real Postgres:

```bash
cd crates/persistence
cargo sqlx prepare -- --all-targets --all-features
```

⚠️ **The trailing flags are not optional**, and this file used to omit them. A
bare `cargo sqlx prepare` compiles only the lib and bins, never sees the
`query!` calls inside `tests/`, and rather than leaving their cache entries
alone it **deletes** them. `sqlx-check` does not catch it either — it runs
without `--all-features`, so those queries are never expanded, and it tolerates
extra entries. The breakage surfaces later as an offline compile error in the
`test-integration` job, far from its cause. Same warning, with the measurement,
in `CLAUDE.md`.

**`sqlx.toml`** sits beside `Cargo.toml` and is read by the macros (the
`sqlx-toml` feature) and by the CLI. It maps `NUMERIC` to `BigDecimal` for
every query that does not annotate its column; why it is a type override
rather than the `preferred-crates` setting sqlx itself suggests is written in
the file. A `sqlx-cli` built without the `sqlx-toml` feature refuses to run
here — install it as the `sqlx-check` job of `.github/workflows/crates.yml`
does.

## Integration tests

DB-backed tests live in `tests/` and are gated on the `integration-tests`
feature — `tests/main.rs` opens with `#![cfg(feature = "integration-tests")]`:

```bash
cargo test -p yog-persistence --features integration-tests
```

⚠️ They are **not** `#[ignore]`d, whatever this file used to say. The runs
report `0 ignored` and `--include-ignored` is a no-op here; without the feature
the whole target compiles to nothing rather than to a list of skipped tests.

They need a live Postgres running with `timescaledb.max_background_workers = 0`
(as configured in `docker-compose.yml`): `sqlx::test` creates a fresh database
per test, and the cagg refresh policies of the baseline (§13) otherwise have
the TimescaleDB job scheduler race the next test's migration DDL on the shared
catalog ("tuple concurrently deleted"). Turning the scheduler on deliberately,
to watch the policies run, has its own recipe in
[`migrations/README.md`](./migrations/README.md).

`DATABASE_URL` must point at the **admin** role (`yog`), not `yog_migrate`:
`sqlx::test` builds a throwaway schema in the maintenance database and
`yog_migrate` lacks CREATE on it. The symptom is every test failing in about a
second on SQLSTATE 42501, which reads like a regression and is not one.

**One file per subject, one single binary.** Cargo auto-discovers every `.rs`
directly under `tests/` as its own test target, which relinks the whole crate
once per file. `autotests = false` in `Cargo.toml` turns that off and declares
`tests/main.rs` as the only target (`--test integration`); every other file is a
plain module of it, and `tests/helpers.rs` holds the sentinels they share
(`pk`, `sg`, `ts`). Adding a test file means creating `tests/<subject>.rs` **and
declaring it in `tests/main.rs`** — without that `mod` line it compiles to
nothing and runs silently.

---

## `watched_pools` — startup allowlist

Under `INGEST_SCOPE=pools`, ingestion is bounded by an allowlist of pools
stored in the `watched_pools` table. The protocol-centric architecture is
preserved — the allowlist bounds **what the indexer subscribes to**, not what it
accepts once received: the source subscribes once per active row instead of
once per program id (`WatchedPoolService::restore_subscriptions`) — one
`logsSubscribe` each under `INGEST_SOURCE=rpc`, the pool addresses in the
stream's `account_include` filter under `INGEST_SOURCE=grpc`. Nothing downstream
is aware of it — no filter, no code path conditioned on a pool list — so
switching scope is a config flip, not a return from static configuration.

The rationale is summarised in the
[root README's *Pool observation model*](../../README.md#pool-observation-model).
The content below is the operational reference.

### Schema

| Column | Type | Purpose |
|---|---|---|
| `pool_address` | `TEXT PRIMARY KEY` | Solana pubkey of the pool |
| `protocol` | `TEXT NOT NULL` | Protocol identifier (`meteora_damm_v2`, etc.) |
| `active` | `BOOLEAN NOT NULL DEFAULT TRUE` | Whether the pool gets a subscription at startup |
| `added_at` | `TIMESTAMPTZ NOT NULL DEFAULT NOW()` | When the pool was added to the allowlist |
| `note` | `TEXT` | Free-form annotation (selection rationale, edge-case marker, etc.) |

A partial index on `(pool_address) WHERE active = TRUE` keeps the lookup cheap
regardless of how many deactivated rows accumulate over time.

Deactivation uses the `active` flag rather than row deletion, to preserve
history and allow reactivation without re-selection.

### Decoupling from `pools`

There is **no foreign key** from `watched_pools.pool_address` to
`pools.pool_address`. The two tables serve different purposes:

- `pools` is a **record** — what the indexer has observed in the transaction stream.
- `watched_pools` is a **configuration** — what the indexer is authorised to ingest.

A pool can legitimately appear in `watched_pools` before it appears in `pools`
(the moment between seeding the allowlist and observing the first transaction).
Forcing a FK would either reject the seed or require pre-populating `pools`
with empty rows, both worse than the current decoupling.

### Current selection

> ⚠️ **Do not reseed from the table below.** It is a *record* of an April 2026
> calibration window, not a shopping list. Every pool in it is described as a
> burst that went quiet — reseeding them subscribes the indexer to dead
> addresses, and it will sit there receiving nothing while looking perfectly
> healthy. Learned the hard way on 4 August 2026, after a database recreate.
>
> To seed a working allowlist, pick pools that are trading **now** — see
> *Choosing pools to watch* below.

The allowlist was seeded from the 7-day activity distribution of `swap_events`
observed during a calibration window in **April 2026** — the timestamps below
are that window's, not a live picture. Pools were chosen to balance
high-signal density (top of the distribution) with edge-case diversity
(lower-activity pools for testing short-lived or thin-liquidity behaviour).

| Pool address | 7d swap count | First swap (UTC) | Last swap (UTC) | Notes |
|---|---:|---|---|---|
| `AKniRboGuKBRAUWh2QvQmMxDppcn8uzDx1LAngADJoBv` | 906 | 2026-04-22 09:02 | 2026-04-22 09:53 | High activity, short burst |
| `8DW1L4yJRm2NNygASN1nFKEXwxLurkozxuYATZCT3gpb` | 818 | 2026-04-22 09:31 | 2026-04-22 09:53 | High activity, short burst |
| `9g2wf7xTBsVxoVnypCdKrUmBtH6Ms1tSzVEJQNj86eHg` | 774 | 2026-04-22 09:43 | 2026-04-22 09:53 | High activity, very short window |
| `5BohNRJgMtSv9C4PqxhvkXL1v1j7gouBoj4usNG8LGH` | 758 | 2026-04-22 09:31 | 2026-04-22 09:53 | High activity, short burst |
| `GpnMyz78yTRiS2oBMroEKEynG7LkjWZq61aaU1MD558L` | 720 | 2026-04-21 09:24 | 2026-04-21 09:59 | High activity, previous day |
| `6bkGH5bdNWym7eP2KKDDbCt5jMn9NB1dV7dN9fbb1Bz8` | 674 | 2026-04-22 09:43 | 2026-04-22 09:53 | High activity, very short window |
| `CfpwKVuB8Y41re9U5qpYmD3oYiDijTcsHe3c3fs8GsFg` | 601 | 2026-04-22 12:23 | 2026-04-22 12:23 | Extreme burst (<1 min) |
| `AMxysMpo34c3aNb5bWW28p4AkXzWJFdM5Wdrtfmy4bMx` | 237 | 2026-04-21 09:59 | 2026-04-21 09:59 | Ephemeral, edge case |
| `EV9h8xS1yF3GJ8LnkaE65hQx5ViCSSeoVaHT6JPaVyPW` | 235 | 2026-04-21 09:24 | 2026-04-21 09:33 | Ephemeral, edge case |
| `59drqEGrECHxMkHPKcr1JZggNfPxNKsrQP5MvCBEY5av` | 234 | 2026-04-21 09:41 | 2026-04-21 09:42 | Ephemeral, edge case |

> **Note on observed activity patterns** — most pools in the selection exhibit
> burst behaviour (high swap count over a short window, then quiescence). This
> is consistent with DAMM v2 being used heavily for memecoin launches.
> Longer-lived pools will be added as the dataset grows.

### Choosing pools to watch

The allowlist decides what the indexer subscribes to, so a seed made of quiet
pools produces a daemon that runs, logs nothing alarming, and collects nothing.
Pick on **recent** activity, not on a historical table.

Meteora's public API ranks them, and its `volume` object is nested — the
30-minute bucket is the one that says "trading right now", where `24h` can be
a burst that ended this morning:

```bash
curl -s "https://damm-v2.datapi.meteora.ag/pools?limit=60&order_by=volume24h&order=desc" \
  | python3 -c "
import json, sys
rows = [(p['address'], p.get('name','?'), p['volume'].get('30m',0), p.get('tvl',0))
        for p in json.load(sys.stdin)['data']]
for a, n, v30, tvl in sorted(rows, key=lambda r: -r[2])[:10]:
    print(f'{a:<45}{n:<18}{v30:>12,.0f}{tvl:>12,.0f}')
"
```

Worth including deliberately, rather than just taking the top of the list:

- **a pool that is central to routing** (SOL-USDC is the universal
  intermediary). Routed transactions are what exercise `event_index`, the
  multi-hop path, and the same-slot ambiguity counter — none of which a set of
  isolated pools will ever trigger;
- **one deep-TVL pool with a USDC quote** and **one thin-TVL, high-turnover
  pool** — the valuation paths behave differently, and a seed made only of
  memecoin pairs leaves half the read paths untested.

### Seeding the allowlist

The seed lives in [`setup_watched_pools.sql`](src/bin/scripts/setup_watched_pools.sql) and is
applied by the migrate binary:

```bash
cargo run -p yog-persistence --bin yog-migrate -- seed-watched-pools
```

It runs under `DATABASE_URL_ADMIN`: the allowlist is *configuration*, not
runtime data, and the convention keeps configuration writes under the admin
role. `ON CONFLICT DO NOTHING` makes it idempotent, and it never deactivates or
removes a row — curating the allowlist stays manual (see *Administration
helpers* below).

Without at least one active row, an indexer started in pool-centric mode has
nothing to subscribe to and exits on `NoSubscriptionTargets` — this step is not
optional.

**The file seeds exactly one pool, and that is deliberate.** SOL-USDC, the
universal routing intermediary: the only pick whose justification does not
decay, and the single most valuable pool to observe, because routed
transactions are what exercise `event_index`, the multi-hop path and the
same-slot ambiguity counter. A committed top-ten would recreate the 4 August
failure described above — hot today, dead next week, and silent about it.

Everything else is picked fresh at seeding time, into the commented block the
file ends with. *Choosing pools to watch* above is the method.

### Administration helpers

These are the four operations you'll run by hand to manage the allowlist
ad-hoc. They are intended for the admin role:

```sql
-- Add a pool
INSERT INTO watched_pools (pool_address, protocol, note)
VALUES ('<pubkey>', 'meteora_damm_v2', 'manual selection: high TVL');

-- Deactivate without losing history
UPDATE watched_pools
SET active = FALSE
WHERE pool_address = '<pubkey>';

-- Reactivate
UPDATE watched_pools
SET active = TRUE
WHERE pool_address = '<pubkey>';

-- List currently active
SELECT pool_address, protocol, added_at, note
FROM watched_pools
WHERE active = TRUE
ORDER BY added_at DESC;
```

The allowlist is read once at indexer startup, when the subscriptions are
opened. Modifying `watched_pools` while the indexer is running has no effect on
the running process — restart the indexer to pick up the change. Hot reload
becomes relevant once user-managed watchlists arrive as a first-class
feature.

### In production

Production ingests over Yellowstone gRPC (`INGEST_SOURCE=grpc`, Alchemy) with
`INGEST_SCOPE=protocols` — one subscription per program id, full
protocol-centric coverage — and does not read `watched_pools`. The table stays
in the schema, and `INGEST_SCOPE=pools` stays supported on either source.

---

## See also

- [`crates/README.md`](../README.md) — workspace architecture, database roles, recipes
- [`migrations/README.md`](./migrations/README.md) — migration conventions (forward-only, GRANTs per migration, local workflow)
- [Root README](../../README.md) — project pitch, status, getting started
