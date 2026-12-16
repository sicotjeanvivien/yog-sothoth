# crates/

This directory hosts the Rust workspace — the engine of yog-sothoth.

The workspace follows a **Domain-Driven Design** layout: domain types and contracts live in `core`, infrastructure and I/O live in dedicated adapter crates (`persistence` for Postgres, `bootstrap` for startup utilities). The six native binaries (`indexer`, `api`, `context`, `signals`, `analytic`, `archive`) are thin assembly layers that wire the pieces together; a one-shot binary (`yog-migrate`) lives next to the migrations it applies.

**How the documentation is organised**: this README covers what is *inter-crate and common* — the dependency graph, the conventions, the database roles, the local workflows, and the cross-crate recipes (adding a protocol, adding an endpoint). Each substantial crate has its own README for its internals; each fact lives in exactly one place, so this file links rather than repeats. For the project-wide pitch and status, see the [root README](../README.md).

---

## Conventions

The same principles guide every crate. They are not aspirational — the code is structured this way today, and a PR that breaks them is unlikely to be accepted.

- **Single responsibility per layer.** `core` knows no I/O. `persistence` knows no business logic. Binaries do no business logic and no SQL — they wire repositories into the runtime and route between them.
- **Repository traits in `core`, implementations in `persistence`.** The trait declares the contract; the implementation provides the SQL. Binaries depend on the trait, never on the concrete type. Where write side and read side have disjoint consumers, the trait is split per consumer (same `Pg*` struct behind both): the owning side keeps `*Repository`, the read lens is named by intent — `*Feed` (paginated time-ordered listing), `*Lookup` (point reads), `PoolCatalog` (see [`core/README.md`](./core/README.md#repository-traits)).
- **Typed errors at every layer boundary.** `RepositoryError` at the persistence boundary, `ApiError` at the HTTP boundary, typed pipeline errors at each indexer stage. A `?` operator that crosses a boundary maps the error explicitly.
- **Skip-and-log over abort-and-die.** Partial failures (a malformed event, a failed insert, a failed detector tick) are logged, counted, and stepped over. Loop-level failures (closed channel, exhausted semaphore, panic) bubble up and trigger a clean shutdown via a shared `CancellationToken`.
- **Domain types are infra-neutral.** Addresses are `Pubkey`. Decimal prices are `rust_decimal::Decimal`. Lossless `u128` values are `BigDecimal` only at the persistence boundary (`NUMERIC(39, 0)` in Postgres). No `sqlx::types` leaks into `core`.
- **A module whose content is re-exported is private.** When a file declares `mod x;` and re-exports from it (`pub use x::Item;`), the re-export is the only path to each item, and the file stays an organisational detail — it can be split or renamed without touching a caller. Two exceptions keep the module visible, each stated by a comment on the line above it: `// Visible: callers need items that are not re-exported here.` (the module is a namespace, re-exported only in part) and `// Visible: target of a doc link (<file>).` (rustdoc resolves a link only to a module it can reach). The CI job `module-visibility` enforces both directions — a visible module without a reason, a reason above a private one; run it locally with `python3 crates/check-module-visibility.py`. The compiler refuses the converse — a private module a caller needs (E0603) — and, in `core`, a public type left with no public path (`#![warn(unnameable_types)]`, an error under clippy's `-D warnings`), which a private module leaves when its parent forgets to re-export a type that appears in a public signature.
- **A worker is a file, and a folder for what only it uses.** Under a binary's `application/workers/`, each long-running loop is `<worker>.rs`, beside a `<worker>/` folder holding the modules nothing else uses — its metrics (`metrics.rs`), its own types (the alarms' `verdict.rs`), its tests. The tests keep the `_tests.rs` suffix inside the folder (`ingestion_alarm/ingestion_alarm_tests.rs`, declared by `#[path]`): `crates/bootstrap/src/exposure_tests.rs` and `check-module-visibility.py` both recognise test code by that suffix, so a bare `tests.rs` would be read as production code. The file-plus-folder shape is the one `indexer/src/infra/grpc/listener.rs` and `listener/` already have for their submodules — not their tests, which `infra/grpc/` groups in its own `tests/` — so the tree says which module belongs to which loop instead of a filename prefix saying it. A crate with a single loop is exempt — `yog-archive`'s `application/worker.rs`. ⚠️ A submodule named `metrics` shadows the `metrics` crate under the `use super::*` of the worker's tests: call it `::metrics::` there.
- **Comments follow the absolute rule of `CLAUDE.md`** (*Comments — absolute rule*). It is not repeated here.
- **A function that changes something is named by a verb that says the change.** A change is state, a metric, a log line or I/O. A pure read may be a noun, the Rust way (`kept()`, `len()`, no `get_`). An event handler is `on_<event>`. A function that both answers and acts splits in two, so the effect is not hidden behind the answer. A constructor that connects or spawns is not a `new`: it is named by what it does (`Daemon::connect`, `DumpStream::take_over`). One exception: the one-function-per-line modules `log.rs` name each function after the event it writes (`log::no_block_time`), because the `log::` prefix at the call site is the verb.
- **Per-protocol typing all the way down.** Domain events, SQL tables, repositories and sub-persistors are all scoped per `(platform, protocol)` pair — `MeteoraDammV2SwapEvent`, `meteora_damm_v2_swap_events`, `PgMeteoraDammV2SwapEventRepository`. The `DomainEvent` enum is two-level: outer variant per protocol, inner sub-enum per event kind. New protocols add a new outer variant without polluting the existing ones. Cross-protocol concepts (`Pool`, `TokenPrice`, `Signal`, …) stay generic, single-table, with a discriminating column where useful.

---

## Structure

```
crates/
├── core/          ← shared library: domain types, AMM math, protocol extraction
├── persistence/   ← Postgres adapter: repository impls, migrations, yog-migrate, backup
├── bootstrap/     ← shared startup utilities: env helpers, secret types,
│                   init_rustls/tracing — and the shared stop (shutdown.rs)
├── indexer/       ← binary: Solana ingestion (JSON-RPC or Yellowstone gRPC) → DB
├── api/           ← binary: axum HTTP server + SSE over the indexed data
├── context/       ← binary: token/pool enrichment (Helius DAS, Jupiter, cp-amm accounts)
├── signals/       ← binary: batch detector engine emitting typed signals
├── analytic/      ← binary: the swaps valued once per pool and hour, frozen once closed
└── archive/       ← binary: pg_dump every 6 h, streamed to an S3 bucket
```

The dependency graph is strict and one-directional:

```
 ┌──────────┐          ┌─────────────┐          ┌───────────┐
 │   core   │◄─────────┤ persistence ├─────────►│ bootstrap │
 │  no I/O  │          └───▲─────▲───┘          └──▲─────▲──┘
 └────▲─────┘              │     │                 │     │
      │                    │     │  ┌─────────┐    │     │
      │                    │     └──┤ archive ├────┘     │
      │                    │        └─────────┘          │
 ┌────┴────────────────────┴─────────────────────────────┴────┐
 │      indexer  ·  api  ·  context  ·  signals  ·  analytic  │
 └────────────────────────────────────────────────────────────┘
```

`core` knows nothing about Postgres, axum, or HTTP clients. It declares traits; the adapters and binaries implement and consume them. Each binary depends only on `core` (types + traits), `persistence` (concrete repos), and `bootstrap` (startup helpers) — `archive` on the last two only. `persistence` uses `bootstrap` too (`SecretUrl`, and the startup helpers of `yog-migrate`); `bootstrap` depends on no workspace crate.

---

## The crates

- **[`core` (`yog-core`)](./core/README.md)** — pure logic and domain types. Domain entities and every repository trait, the two-level `DomainEvent`, the Anchor `event_cpi` extraction pipeline, the `SignalDetector` contract, AMM math, pagination primitives. No I/O.
- **[`persistence` (`yog-persistence`)](./persistence/README.md)** — the Postgres adapter. `Pg*` repository implementations, the forward-only migration suite, the `yog-migrate` binary, the SQLx offline cache, the query-shape policy (inline `query!` / VIEW / `QueryBuilder`), and the `watched_pools` operational reference.
- **[`bootstrap` (`yog-bootstrap`)](./bootstrap/README.md)** — shared startup utilities: env parsing primitives, the two secret types (`SecretUrl`, `SecretKey`) and the `Endpoint` that holds an address apart from its credential, `ConfigError`, `init_rustls()`, `init_tracing()`, the shared stop (`shutdown_signal()`, `TaskEnd`, `Stop`), and — behind the `heartbeat` feature, for `archive`, `signals`, `indexer`, `analytic` and `context` — the Healthchecks.io dead man's switch. The decision rule for adding anything: *does this run identically in every binary's `main()`?* If it varies even slightly, it stays in the binary.
- **[`indexer` (`yog-indexer`)](./indexer/README.md)** — the ingest daemon. A `TransactionSource` port with two implementations — JSON-RPC (listener → dispatcher → fetch) and Yellowstone gRPC — chosen by `INGEST_SOURCE`, feeding a bounded worker, `TransactionProcessor`, per-protocol sub-persistors, Prometheus metrics. Beside them, the ingestion alarm: a Healthchecks.io check fails when the ingestion stops writing events.
- **[`api` (`yog-api`)](./api/README.md)** — the read-only HTTP server. Eighty `/api` endpoints beside the two probes `/healthz` and `/readyz`, cursor pagination, RFC 9457 errors, and the shared SSE poller behind the live signal stream.
- **[`context` (`yog-context`)](./context/README.md)** — the enrichment daemon. Three workers: token metadata (Helius DAS), USD prices (Jupiter Price V3), and pool-account property backfill. The last one names no protocol — it iterates one `PoolAccountResolver` per protocol (cp-amm and DLMM today), each owning its queue and its satellite table.
- **[`archive` (`yog-archive`)](./archive/README.md)** — the backup daemon. Every six hours, `pg_dump` under the read-only `yog_archive` role, streamed to an S3-compatible bucket, checked by a `pg_restore` that reads every block, and signalled to a dead man's switch. It never restores: the proven procedure is in [`persistence/README.md`](./persistence/README.md#backup-and-restore).
- **[`signals` (`yog-signals`)](./signals/README.md)** — the signal engine. Batch detectors at per-detector cadence, stateless between ticks, cooldown-based dedup with severity escalation; two detectors today: swap-flow imbalance, TVL drain. Beside them, the materialisation alarm: a Healthchecks.io check fails when a continuous aggregate stops being materialised.
- **[`analytic` (`yog-analytic`)](./analytic/README.md)** — the analytic writer. Every five minutes, one transaction: the DAMM v2 swaps of the open hours valued into a fact table per pool and hour, the protocol aggregate summed from those facts, the protocol TVL measured; each hour frozen ten minutes after its close and never written again. The api's measures — `/api/swaps/…`, `/api/tvl…`, `/api/protocols/{protocol}/…` and the others — read what it writes.

---

## Database roles

All coordination between the binaries happens through the schema, and the schema enforces who may write what. Migrations are forward-only and flow exclusively through `yog-migrate`; each runtime process connects under its own least-privilege role. **Every runtime role reads every table and VIEW** — the default privileges of `setup_roles.sql` grant `SELECT` to all of them — so the table below lists what each one may *write*, and nothing outside it:

| Role | Permissions | Used by |
|---|---|---|
| `yog_migrate` | DDL — owns the schema, applies migrations; the only writer of `api_clients` and `api_keys`, through the API-key commands; ⚠️ carries `lock_timeout=3s` for its jobs, lifted by `yog-migrate` but not by `cargo sqlx migrate run` | `yog-migrate` binary, `cargo sqlx migrate run` |
| `yog_indexer` | `INSERT, UPDATE` on the event tables, `pools` (table-level), `pool_current_state`, `network_status` and `observed_slot_ranges`; `nextval` on the sequences of the event tables only | indexer |
| `yog_api` | writes nothing | api |
| `yog_context` | `INSERT, UPDATE` on `token_metadata`, `token_last_price` and every per-protocol pool-properties satellite; `INSERT` only on `token_prices`; `UPDATE` on the pool-property columns of `pools` — **the sole writer of account-derived properties** | context |
| `yog_signals` | `INSERT` (append-only) on `signals`; `EXECUTE` on `yog_cagg_materialization_backlog()`, which no other role holds | signals |
| `yog_analytic` | `INSERT` on the `analytic_*` tables, plus `UPDATE` and/or `DELETE` on those it rewrites — granted table by table, in the migration that creates each; on `analytic_token_periods`, `SELECT` only and `EXECUTE` on `yog_replace_token_periods()`, its one writer (054) | analytic |
| `yog_archive` | `SELECT` on every schema, granted schema by schema by `setup_roles.sql` at each run; writes nothing | archive |
| admin (e.g. `yog` superuser) | Full — provisioning, `cargo sqlx prepare`, ad-hoc operations | tooling only, never a running service |

The role split is the safety net, not a bug: calling a write method from the api process fails with `permission denied` from Postgres itself, by design. Nor can a runtime role write through what `PUBLIC` holds by default: `setup_roles.sql` takes back TimescaleDB's job API (`add_job` and its siblings) and `TEMP` on the database, and `tests/runtime_role_writes.rs` proves each refusal under the role itself. Provisioning mechanics (`setup_roles.sql`, default privileges) are documented in [`persistence/README.md`](./persistence/README.md#setup_rolessql).

**Where the grant stops and discipline starts.** `yog_context` is the sole writer of the account-derived properties *by grant*: on `pools` it holds `UPDATE` on four named columns only (`token_a_mint`, `token_b_mint`, `fee_bps`, `needs_refresh`), which is what keeps `protocol` and the `*_seen_at` timestamps the indexer's. The reverse is not enforced: `yog_indexer` holds table-level `UPDATE` on `pools`, so nothing in Postgres stops it writing a property value — that it only ever writes identity and raises `needs_refresh` is a property of the code, not of the schema. The satellites are the enforced half: the indexer has no grant on them at all. Both directions are pinned by `tests/privileges.rs`.

---

## Local development

Two workflows are supported.

### A. Docker (default, easiest)

```bash
# Postgres only — when running native cargo run alongside
docker compose up -d

# Full backend stack (postgres + migrate + indexer + api + context + signals + analytic)
docker compose --profile backend up -d --build

# Everything including the Next.js dashboard (still the dev shape)
docker compose --profile full up -d --build

# The production shape: the same stack under an overlay (scheduler on,
# no published port, memory limits). Its header explains the why.
docker compose -f docker-compose.yml -f docker-compose.prod.yml --profile full config

# Tail a service's logs
docker compose logs -f yog-indexer

# Tear down with volume removal (full reset)
docker compose --profile full down -v
```

### B. Native `cargo run` (faster inner loop)

```bash
# 1. Start Postgres only
docker compose up -d

# 2. Provision everything: roles + structural privileges, then the migrations,
#    then the watched-pools allowlist. Idempotent — safe to re-run, and safe
#    to run against a second database of the same cluster.
#    (Reads DATABASE_URL_ADMIN and DATABASE_URL_MIGRATE from .env.)
cargo run -p yog-persistence --bin yog-migrate -- bootstrap

#    …or one step at a time:
#      … -- setup-roles          (DATABASE_URL_ADMIN)
#      … -- migrate              (DATABASE_URL_MIGRATE, the default with no arg)
#      … -- seed-watched-pools   (DATABASE_URL_ADMIN)

# 3. Review the allowlist before starting the indexer. The seed ships ONE pool
#    — SOL-USDC, the routing hub, the only pick whose rationale does not decay.
#    A pool that has gone quiet subscribes fine and collects nothing, so add
#    pools trading NOW: see persistence/README.md → "Choosing pools to watch".
psql "postgresql://yog:yog@localhost:5433/yog_sothoth" -c \
    "SELECT pool_address, note FROM watched_pools WHERE active;"

# 4. Run the binary you're working on
cargo run -p yog-indexer    # or yog-api, yog-context, yog-signals, yog-analytic

# Hit the api
curl http://127.0.0.1:5000/healthz
curl -H "Authorization: Bearer <key>" http://127.0.0.1:5000/api/signals | jq
```

**Port gotcha:** the `.env` URLs use `localhost:5433` (the host-side Docker
port mapping). Inside the Docker network the port is `5432` — each compose
service rewrites the URL in its `command`. Natively you talk to `localhost:5433`.

### Building, testing, linting

```bash
cargo build
cargo fmt --all
cargo test --workspace --all-features

cargo clippy -p yog-analytic -p yog-api -p yog-archive -p yog-bootstrap -p yog-core -p yog-context \
    -p yog-indexer -p yog-persistence -p yog-signals \
    --all-targets --all-features -- -D warnings

# Doc links — the whole workspace; the private-items flag is required, or a
# library's private docs are never checked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items

# DB-backed integration tests (need live Postgres, see persistence/README.md)
cargo test -p yog-persistence --features integration-tests
```

The Rust version is pinned in `rust-toolchain.toml` at the repo root — don't override it.

---

## CI

Four workflows, and each one starts on **every** pull request. Its first job,
`changes`, diffs the PR against its base and lets the real jobs run only when
the PR touches the workflow's paths; its last job, `verdict`, is green only when
every job succeeded or was skipped — any other result turns it red, one GitHub
does not document included (`abandoned`). Its rule is one local action,
`.github/actions/verdict/`, which the `verdict-gate` job of `scripts.yml` tests. The
four verdicts — `Verdict (crates)`, `Verdict (web-quality)`,
`Verdict (web-docker)`, `Verdict (scripts)` — are what the ruleset of `main`
requires before a merge. Starting everywhere is the point: a required check
that never starts stays "Expected", and blocks the merge for good. On a push to
`main`, the `paths:` filter of each workflow still decides. The `changes` step
is one local action, `.github/actions/changes/` — its script says which three
traps it avoids (renames, quoted non-ASCII paths, a broken pattern). ⚠️
**Changing a PR's base does not re-run the verdicts**: GitHub reports it as
`edited`, which the workflows do not listen to, because every title or body edit
is `edited` too. After retargeting a PR, push a commit or close and reopen it.

- **`crates.yml`** — Rust workspace: `check` (then `cargo doc` with `-D warnings`, the only check on intra-doc links), `check-per-crate` (one `cargo check -p <member>` per crate — `check` passes the whole workspace in a single call, where Cargo unifies features and a crate that forgot to declare one is kept green by its siblings), `module-visibility` (see *Conventions*), `fmt`, `clippy -D warnings`, `test`, `test-integration`, `audit`, `sqlx-check` (spins up TimescaleDB, applies migrations, verifies the committed `.sqlx/` cache), `contract` (regenerates the web's zod schemas from the committed `web/public/openapi.json` and fails on any difference)
- **`web-quality.yml`** / **`web-docker.yml`** — the frontend (see [`web/README.md`](../web/README.md))
- **`scripts.yml`** — what no other workflow reads: `shellcheck` over every tracked `*.sh` (`docker/update.sh`, `docker/deploy-entry.sh`, `docker/observe.sh`, `docker/pull-images.sh`, `web/audit.sh`, `web/audit-issues.sh`, `.github/actions/changes/changes.sh`, `.github/actions/verdict/verdict.sh`), `actionlint` over the workflows, with shellcheck on their `run:` scripts, and `observe-gate` (`docker/observe.sh`: every bypass refused by the gate and by root, its output filters strict)
- **`audit.yml`** — not one of the four: every day at 05:17 UTC and on demand, the two dependency audits of `main` (`cargo audit`, `web/audit.sh`) with the exceptions of the PRs, so that an advisory published against an unchanged lockfile is seen without waiting for a push. On `main`, each advisory opens an issue, closed once it is gone (`web/audit-issues.sh` on the npm side)
- **`cache-cleanup.yml`** — not one of the four: when a PR closes, deletes its Actions caches; every Monday at 04:00 UTC, sweeps the caches of closed PRs left behind and prunes the stale generations of `main`'s (rules in `.github/cache-rules.jq`)
- **`dependabot.yml`** — not a workflow: every Monday at 05:00 UTC, one PR per ecosystem with every newer version, majors included. What it never proposes is listed in `.github/versions-checked-by-hand.md`, checked by hand

---

## Adding a new protocol

The "voie 3" per-protocol shape means a new protocol creates new domain types, new SQL tables, new repositories, and a new sub-persistor — but each step follows a clean pattern, and the dispatch points stay narrow.

### 1. In `core`

**Extraction side**:

- Create a module under `application/extraction/<platform>/<product>/` (e.g. `extraction/meteora/dlmm/`). Split responsibilities following the DAMM v2 pattern: `events.rs` for wire events (borsh mirrors), `extractor.rs` for walking inner instructions, `translator.rs` for wire → domain translation.
- Create a top-level struct (e.g. `MeteoraDlmm`) and implement `EventExtractor`. Its input is a `OnChainTransaction` — the neutral shape every source adapter fills — so no protocol handler ever names a transport.
- ⚠️ **Answer `EventExtractor::is_implemented` honestly.** It has no default, so the compiler asks: `false` while the body is a stub, `true` when it really extracts. It decides whether the ingestion *subscribes to the program id*, so a `true` on a stub buys a firehose — every transaction of the program fetched or streamed, decoded, and discarded — for zero rows. Flip it in the same change that fills the extractor.
- Add a new branch to `ExtractionDispatcher::extract` that routes the new `Protocol` variant to the new struct, and one to `ExtractionDispatcher::implemented_protocols` beside it.

**Domain side**:

- Create per-event modules under `domain/<platform>/<product>/{event_kind}/` with `model.rs` and `repository.rs`. Event structs are prefixed with the protocol (e.g. `MeteoraDlmmSwapEvent`), as are their cursor types, which take the event's full name (`MeteoraDlmmSwapEventCursor`).
- Add the sub-enum `<Platform><Product>Event` in `domain/<platform>/<product>.rs` with one variant per event kind.
- Add an outer variant in `DomainEvent` (`domain/event/domain_event.rs`) and update the accessor methods (`pool_address`, `signature`, `timestamp`, `protocol`, `kind`) to match.
- For a protocol the `Protocol` enum does not name yet (`domain/protocol/model.rs`): its variant, its program-id constant, its arm in `program_id()`, `as_str()` and `FromStr`, and its entry in `all()`. ⚠️ The compiler refuses a `program_id()` or `as_str()` that misses it, both being exhaustive matches, and says nothing for the other two: `all()` is a literal slice and `FromStr` ends on `_ => Err(…)`. Missing from `all()`, the protocol is skipped by everything that iterates it — `implemented_protocols` (no subscription), `from_program_id` (its accounts refused as `UnknownProgram`), the analytic periods, the API's protocol catalog. Missing from `FromStr`, a row naming it in a cross-protocol table (`pools`, `signals`, …) fails every read whose result holds it — a page of pools, a lookup — as `RepositoryError::Integrity`, the other protocols' rows of that page with it.

**Account side** — the properties events never carry (mints, base fee, fee shape):

- Decode the pool account in `application/decoder/<platform>/<product>.rs`, returning a `DecodedPoolAccount` from the account bytes alone. It guards on the Anchor discriminator; the program id is guarded by the dispatch in `decode_pool_account` — neither is redundant (see [`core/README.md`](./core/README.md#responsibilities)).
- Add a branch to `decode_pool_account` (`application/decoder.rs`) routing the new `Protocol`.
- Add the matching variant to the two-level `PoolAccountProperties` (`domain/pool_account/`). It is matched exhaustively downstream, so the compiler points at every site that must follow.
- Ground the decoder on **real mainnet accounts** before trusting it: a synthetic test builds the buffer with the same constants the decoder reads it with, so both agree on a wrong offset. Fixtures go under `core/tests/fixtures/<product>/accounts/` (`damm_v2/`, `dlmm/`).

### 2. In `persistence`

- Add a migration that creates the per-protocol tables (`<platform>_<product>_<event_kind>_events`). Each table holds only the columns relevant to the protocol. Include `GRANT INSERT, UPDATE ON <new_table> TO yog_indexer;`.
- Add the **pool-properties satellite** `<platform>_<product>_pool_properties` in the same or a following migration: one row per pool, primary-keyed on `pool_address`, holding what exists for this protocol only — `pools` stays the cross-protocol registry. Copy the shape from `001_baseline.sql` §9, the DLMM satellite: a `protocol TEXT NOT NULL GENERATED ALWAYS AS ('<the protocol>') STORED` column plus a composite `FOREIGN KEY (pool_address, protocol) REFERENCES pools (pool_address, protocol) ON DELETE CASCADE` **instead of** the single-column FK, so the row cannot claim a protocol the registry disagrees with. Grant it to `yog_context` (its sole writer), not to `yog_indexer`.
- Add every new table's line to the privilege matrix in `tests/privileges.rs`. The suite asserts in both directions, so a missing GRANT and an extra one both fail — read the failure as a question before editing either side.
- Extend the cross-protocol VIEWs with a new `UNION ALL` branch per VIEW (in a new migration redefining them), the `protocol` literal injected.
- Implement the new `Pg<Platform><Product><EventKind>EventRepository` traits in `persistence/src/repositories/<platform>/<product>/`. Follow the `Row + TryFrom<XxxRow> for XxxDomain` convention.
- Implement the satellite's `PoolAccountResolver` (write + queue) on a `Pg*` struct. Its `list_unresolved` reads `pools` alone, in an `unresolved_pools.sql` whose filter is the predicate of `pools_unresolved_by_protocol_first_seen` (061) word for word, and never the satellite: `fee_bps` is written only after a satellite write succeeds, and a migration that adds a satellite column raises `needs_refresh`. ⚠️ It **must** filter on its own protocol: a pool of a protocol this resolver cannot read keeps a NULL registry column for as long as nothing else resolves it — get it wrong and the queue starves behind pools this resolver can never store.
- Give the analytic writer the protocol's swaps: a module beside `repositories/analytic/meteora_damm_v2.rs` that prices its pools' tokens and values its swaps for one tranche, called from `PgAnalyticRepository::write_cycle` (`crates/analytic/README.md`, *The price of a token in a pool*). ⚠️ The anchor counts a token's pools in the tranche: with two protocols, the count must span both. It needs no guard of its own: `CycleWrite::without_written` has already taken the valued tranches and frozen hours out of its range. The same module counts the protocol's pools born per hour (`upsert_births`, from its `initialize_pool` table), called beside it, and measures the TVL of its pools discovered in each window, first seen without that birth (`measure_discovered_tvl`), called beside the TVL.
- Regenerate `.sqlx/` (`cd crates/persistence && cargo sqlx prepare -- --all-targets --all-features`).
- Re-export the new repositories from `lib.rs`.

### 3. In `indexer`

- Create a sub-persistor `<Platform><Product>EventPersistor` under `application/services/<platform>/<product>/event_persistor.rs`. It owns the per-protocol repos plus an `Arc<PoolMaintenance>`. Its `persist` method matches on the protocol's sub-enum and dispatches to per-variant `persist_<kind>` methods.
- Add a new branch in `EventPersistor::persist` that delegates `DomainEvent::<NewProtocol>(e)` to the new sub-persistor.
- In `bootstrap/daemon/init.rs::init_event_persistor`, instantiate the new sub-persistor with its repos plus the shared `PoolMaintenance`, and wire it into the top-level `EventPersistor`.

### 4. In `context`

- Push the new `Pg*` resolver into the `pool_account_resolvers` vec in `bootstrap/daemon.rs`. That is the whole wiring: `PoolAccountWorker` names no protocol and iterates the vec — DLMM was added in exactly one line here and the worker was untouched.

### 5. In `api` (when read access is needed)

- If the protocol introduces new event kinds the API wants to expose, add a service under `application/services/`. A service goes under `services/<platform>/<product>/` only when its repository, params and result are irreducibly that product's; cross-protocol services stay at the root and must not name a protocol in their constructor.
- Add handlers and DTOs as needed. For a cross-protocol read surface, point the handler at the matching VIEW; for protocol-specific detail, point at the table directly.

### 6. In `signals` and `web`

- The flow-imbalance and TVL-drain detectors are built per protocol in `signals/src/bootstrap/daemon.rs`, each with its own settings. A new protocol has neither until it gets its own instances — a choice of thresholds, not a line to copy, and nothing asks for it.
- Give it its label in `formatProtocolLabel` (`web/src/lib/format/format-protocol.ts`); once the contract is regenerated, `npm run typecheck` asks for it.
- Its line in the dashboard menu, which is also the list the Overview's activity table and the About page show: its `ProductKey` (`web/src/components/dashboard/sidebar/sidebar-keys.ts`), its entry under its platform in `sidebar-nav.ts` with its label in `web/messages/*/dashboard.json`, and its protocol in `PROTOCOL_OF` (`web/src/components/dashboard/overview/protocol-activity.tsx`), which `npm run typecheck` asks for once the `ProductKey` exists. ⚠️ Nothing asks for its entry in the About page's `OBSERVED` (`web/src/components/marketing/about/about-scope.tsx`): without it, the page says "Soon".

### 7. Tests

Add fixture transactions under `core/tests/fixtures/` — they stay in `core`, they are data — and extend the extraction tests in `indexer/src/infra/rpc/tests/fixture_pipeline_tests.rs`, one directory over from the adapter that turns a fixture into an `OnChainTransaction`. Add the account fixtures mentioned in step 1, and the privilege-matrix lines mentioned in step 2. ⚠️ The extraction oracle (`indexer/src/infra/rpc/tests/extraction_oracle_tests.rs`) runs `MeteoraDammV2` alone over `core/tests/fixtures/damm_v2`, against a golden digest (`indexer/testdata/golden/extraction.txt`): it witnesses no other protocol. The new one needs its own — its extractor, its fixtures, its golden file.

### What stays narrow

There is no central registry. A protocol is added by writing isolated per-protocol code plus a fixed, short list of dispatch points — one per concern, each a single branch or a single line:

| Dispatch point | In | Concern |
|---|---|---|
| `ExtractionDispatcher::extract` | `core` | transaction → events |
| `ExtractionDispatcher::implemented_protocols` | `core` | whether the ingestion subscribes to it at all |
| `decode_pool_account` | `core` | account bytes → properties |
| `PgAnalyticRepository::write_cycle` | `persistence` | tranche valuation, births and discovered TVL |
| `MEASURED` (`repositories/analytic.rs`) | `persistence` | the protocols whose hours count 0 without a fact, protocol and pools alike; a protocol missing here gets no protocol hour written |
| `EventPersistor::persist` | `indexer` | event → sub-persistor |
| `init_event_persistor` (`bootstrap/daemon/init.rs`) | `indexer` | sub-persistor instantiation |
| `pool_account_resolvers` vec (`bootstrap/daemon.rs`) | `context` | property backfill |
| `From<domain::Protocol>` in `http/dto/response/protocols/protocol_response.rs` | `api` | protocol name in the contract (then regenerate it) |
| `PoolService::get_pool` (`application/services/pool_service.rs`) | `api` | the pool's protocol properties in `/api/pools/{pool}` |
| the `match` of the nine `Pg*EventRepository` of the on-chain lists (`PgSwapEventRepository`, …, `PgPoolChangeEventRepository`) | `persistence` | the protocol's event tables in the on-chain lists (a `UNION ALL` at the root) |
| the `event_tables!` list of each on-chain collection's `*Table` (`core/src/domain/<collection>/repository.rs`) and the `match` of its `Pg*EventRepository`'s `live_tip`/`live_after` (`<collection>/live.rs`) | `core`, `persistence` | the protocol's tables streamed on `/api/live`, one poller each |
| `ProtocolTvlPart` (`core/src/domain/protocol_tvl/part.rs`), `protocol_part` (`persistence/src/repositories/protocol_tvl/rows.rs`) and the `meteora_damm_v2_of` beside each block's response (`api/src/http/dto/response/tvl/`) | `core`, `persistence`, `api` | the part of a TVL reading only the protocol has, and its block in `tvl` |
| `SwapActivityPart` (`core/src/domain/swap_activity/part.rs`), `protocol_part` (`persistence/src/repositories/swap_activity/rows.rs`) and `meteora_damm_v2_of` (`api/src/http/dto/response/swaps/activity/`) | `core`, `persistence`, `api` | the part of a swaps row only the protocol has, and its block in the swaps responses |
| `PgRotationRunRepository::find_measured_since` | `persistence` | when the protocol's rotation runs are measured from (`None` while its writer does not draw them) |
| `PgClaimTotalsRepository::find_measured_since` | `persistence` | when the protocol's claims are valued from (`None` while its writer does not value them) |
| `PgPositionFirstDepositsRepository::find_measured_since` | `persistence` | when the protocol's first deposits are written from (`None` while its writer does not write them) |
| `PgPositionChangeCountsRepository::list_tranches` | `persistence` | the protocol's position changes per five-minute tranche, read from its own `*_position_changes_every` function (empty without one) |
| `SwapEvent`, `LiquidityChangeEvent`, `PoolCreationEvent`, `PositionChangeEvent`, `PositionFeeClaimEvent`, `ProtocolFeeClaimEvent`, `RewardClaimEvent`, `RewardChangeEvent`, `PoolChangeEvent` and their `From` in `http/dto/response/` | `core`, `api` | the protocol's variant and its block in the on-chain lists |
| `formatProtocolLabel` (`web/src/lib/format/format-protocol.ts`) | `web` | display label |

The two-level enums (`DomainEvent`, `PoolAccountProperties`, `ProtocolTvlPart`, `SwapActivityPart`) and the switch of `formatProtocolLabel` are matched exhaustively, so adding a variant breaks the build, or the web's typecheck, at each site that must follow instead of silently dropping the protocol.

---

## Adding a new API endpoint

For a route that reads existing data (no new tables), the workflow is contained. A route's path comes first, from [the rules](./api/README.md#what-a-route-may-return):

### 1. Extend the relevant repository trait in `core`

If the endpoint needs a query that doesn't exist yet, add the method to the trait in `core/src/domain/<aggregate>/repository.rs`. Document the ordering and pagination contract.

### 2. Implement the new method in `persistence`

Add the SQL in the corresponding `Pg*Repository` impl (see the [query-shape policy](./persistence/README.md#choosing-how-to-write-a-query) — inline `query!`, VIEW, or `QueryBuilder`). Regenerate `.sqlx/`.

### 3. Add the handler in `api`

- Create or extend a module under `api/src/http/handlers/`: the folder of the collection, the file of the cut (a file of its own for a single cut).
- Create request/response DTOs in `api/src/http/dto/` (request validation happens here, before any DB call). They derive `ToSchema` (`IntoParams` and `#[serde(deny_unknown_fields)]` for a query; a route that takes none extracts `Query<NoQuery>`), with their wire forms named — see [the contract](./api/README.md#the-contract).
- Declare the route on its handler with `#[utoipa::path]` and mount it in `http.rs::api_routes` with `.routes(routes!(…))` — never `.route("/api/…")`, which serves it without a contract. It is mounted in `closed` and takes a key; a route that answers without one goes in `open` and declares the key optional, `security((), ("apiKey" = []))` — see [Authentication](./api/README.md#authentication).
- Regenerate the contract and commit it: `YOG_WRITE_OPENAPI=1 cargo test -p yog-api contract`, then `npm run gen:api` in `web/`.
- A **new service** is reached through `AppState`, in two places and two layers: its field in `api/src/http/state.rs`, and its construction in `api/src/bootstrap/app_state.rs::build_app_state`, where the repositories are wired in.
- Reuse `ApiError` for error mapping; the `From<RepositoryError>` impl handles repository failures uniformly.

### 4. Verify

```bash
cargo run -p yog-api
curl -H "Authorization: Bearer <key>" http://127.0.0.1:5000/api/<your-endpoint> | jq
```

### Conventions

- **Pagination** — all collection endpoints use cursor-based pagination via `Page<T>` and a domain-specific cursor type. Default `limit = 50`, hard cap `200`.
- **Error responses** — RFC 9457 Problem Details (see [`api/README.md`](./api/README.md#error-responses)).
- **Contract** — the OpenAPI document `api/openapi.json` is derived from the routes, the web's zod from it; `cargo test` fails when the document is stale, CI's `contract` job when the zod is.
- **Validation** — client-supplied data is validated at the handler boundary, before any DB call.
- **Pubkeys** — base58 strings in responses (matching `Pubkey::Display`); same format on input.
- **Timestamps** — RFC3339 / ISO8601.
