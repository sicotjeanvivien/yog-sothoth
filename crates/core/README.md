# yog-core

Pure logic and domain types. No I/O, no runtime, no database.

Every other crate depends on this one: it declares the domain entities, the repository traits that define every persistence contract, the event-extraction use case, and the AMM math. For the workspace-level picture (dependency graph, conventions, database roles, the add-a-protocol recipe), see [`crates/README.md`](../README.md).

---

## Layout

```
core/src/
├── domain/                ← entities + repository contracts
│   ├── meteora/damm_v2/   (one module per event kind — 19 today — each with
│   │                       model + repository trait; swap_event/ also
│   │                       MeteoraDammV2TradeDirection; damm_v2.rs holds the
│   │                       MeteoraDammV2Event sub-enum; pool_properties/ holds
│   │                       this protocol's satellite payload; pool_fees/ the
│   │                       fee parameters a creation or fee update carries;
│   │                       the part of a TVL reading and of a swaps row only
│   │                       this protocol has; MeteoraDammV2*Change, the events a
│   │                       position, reward or pool change is one of)
│   ├── meteora/dlmm/      (pool_properties/ only — events not extracted yet)
│   ├── pool/              (Pool, PoolRepository — cross-protocol registry; PoolEntry,
│   │                       PoolScope — the catalog PoolCatalog pages)
│   ├── pool_current_state/(CQRS projection of the latest per-pool state)
│   ├── analytic/          (CycleWrite — what one cycle of yog-analytic writes,
│   │                       and which hours it freezes; AnalyticRepository;
│   │                       Window, FrozenPeriod and TranchePeriod — what a measure is read over,
│   │                       ProtocolBucket — one bucket of a series; TvlMeasure and the hour
│   │                       it is written to; LockedReading, what the locked reading of that
│   │                       hour did; rotation_run.rs — the run's two thresholds and
│   │                       quoted mints)
│   ├── swap_activity/     (SwapActivity, by protocol and by pool — SwapActivityLookup;
│   │                       SwapActivityPart, the part only one protocol has)
│   ├── swap_event/, liquidity_change_event/, pool_creation_event/,
│   │   position_change_event/, position_fee_claim_event/, protocol_fee_claim_event/,
│   │   reward_claim_event/, reward_change_event/, pool_change_event/
│   │                       (an enum per protocol over its own event type — the on-chain
│   │                       lists, each with its *EventLookup; a DAMM v2 position, reward
│   │                       or pool change is one of several events, MeteoraDammV2*Change
│   │                       under meteora/damm_v2/; each with its *Table, the tables it is
│   │                       written in)
│   ├── event/             (the two-level DomainEvent enum; EventScope, EventCursor and its
│   │                       window_start; EventPosition, TransactionPosition — where an event
│   │                       sits; EventTable and event_tables! — the tables a collection is
│   │                       written in; LiveRecord, LiveEventFeed — a collection read live,
│   │                       table by table, by id; InsertOutcome — what an idempotent insert did)
│   ├── pool_creations/    (PoolCreations, by protocol, and its PoolCreationsPart; CreatorBirths
│   │                       and its cursor — PoolCreationsLookup)
│   ├── liquidity_moves/   (LiquidityMove and its LiquidityMoveLock, LiquidityFlows and
│   │                       LiquidityTotals, its order,
│   │                       list (scope and kind) and cursor —
│   │                       LiquidityMoveLookup)
│   ├── rotation_runs/     (RotationRun, its totals, order, scope and cursor; RunSplit, a bar's
│   │                       volume split by the runs —
│   │                       RotationRunLookup; TranchePeriod, through the last tranche
│   │                       written, in analytic/)
│   ├── position_change_counts/ (PositionChangeCounts, a protocol's positions opened, locked,
│   │                       split and closed — PositionChangeCountsLookup)
│   ├── claim_totals/      (ClaimTotals, the claims of fees or rewards by protocol —
│   │                       ClaimTotalsLookup)
│   ├── position_first_deposits/ (PositionFirstDeposits, the first deposits of the positions
│   │                       opened in a pool that already existed — PositionFirstDepositsLookup)
│   ├── protocol_tvl/      (ProtocolTvl, a reading at an instant; ProtocolTvlChange, from the
│   │                       reading a window before; TvlChangeTotal — ProtocolTvlLookup;
│   │                       ProtocolTvlPart, the part only one protocol has)
│   ├── liquidity_turnover/ (LiquidityTurnover, a window's volume over the last TVL)
│   ├── discovered_tvl/    (ProtocolDiscoveredTvl — DiscoveredTvlLookup)
│   ├── token_tvl/         (TokenTvl, a protocol's tokens at its last reading, ranked by TVL
│   │                       or locked — TokenTvlLookup; read.rs, its order, cursor, total and page)
│   ├── vesting_unlocks/   (VestingUnlock, what the vesting locks release after the last
│   │                       reading — VestingUnlockLookup; read.rs, its order, cursor and page)
│   ├── protocol_activity/ (ProtocolActivityLookup: the frozen hours every measure is read over)
│   ├── token_activity/    (TokenActivity, its cursor and page — TokenActivityFeed, by volume)
│   ├── signals/           (Signal, Severity, SignalDetector, EvalContext,
│   │                       SignalRepository + SignalFeed and its SignalFilter,
│   │                       DetectorError)
│   ├── swap_flow/         (PoolSwapFlow — directional volume read model)
│   ├── liquidity_flow/    (PoolLiquidityFlow — windowed add/remove + TVL read model)
│   ├── token_metadata/    (TokenMetadata + repo; TokenEntry, its latest price beside it)
│   ├── token_price/       (TokenPrice + repo, PriceProvider)
│   ├── kept_prices/       (KeptPrices — what the price series already records,
│   │                       and what a new observation must say to earn a row)
│   ├── price_candidate/   (PriceCandidate — how often a candidate mint is
│   │                       asked of the price source, by class)
│   ├── unpriced_mints/    (UnpricedMints — which mints the price source
│   │                       answered without a price, and when to ask again)
│   ├── network_status/    (singleton snapshot)
│   ├── observed_slots/    (ObservedSlots — the slots an ingestion session
│   │                       watched; a range nobody watched is their complement, in SQL)
│   ├── materialization_backlog/ (MaterializationBacklog — how long each
│   │                       continuous aggregate's oldest raw row has waited,
│   │                       and the lateness rule; the alarm's read model)
│   ├── announcements/     (Announcement + AnnouncementLookup — operator → users
│   │                       banner; severity deliberately distinct from signals';
│   │                       AnnouncementEntry, its status and cursor, for the list)
│   ├── watched_pool/      (allowlist)
│   ├── auth/              (api_client/, api_key/, ticket/, credential_text.rs —
│   │                       who calls the API; see Responsibilities)
│   ├── protocol/          (Protocol enum), freshness_status/
│   └── pool_account/      (DecodedPoolAccount = PoolRegistryProperties for
│                           `pools` + two-level PoolAccountProperties for the
│                           satellite; PoolAccountResolver)
├── application/
│   ├── extraction/        ← transaction → domain events use case
│   │   ├── meteora/damm_v2/ (events.rs borsh mirrors, extractor.rs, translator.rs)
│   │   ├── meteora/dlmm.rs  (MeteoraDlmm — the stub extractor)
│   │   ├── anchor_event.rs  (generic Anchor event_cpi decoder)
│   │   ├── on_chain_transaction.rs (OnChainTransaction — the neutral input)
│   │   ├── conformance.rs   (the contract adapters must satisfy — `test-support`)
│   │   ├── event_extractor.rs / extraction_dispatcher.rs
│   │   ├── extraction_failure.rs / anchor_decode_error.rs / translation_error.rs (its errors)
│   │   └── outcome.rs       (ExtractionOutcome)
│   └── decoder/           ← account bytes → pool properties use case
├── amm/                   ← pure AMM math (damm_v2/ — fees, price and fee scheduler; dlmm.rs; common.rs is dormant)
├── tools/                 ← Page<T>, Cursor enum; sum_known, the sum of terms that may be unknown
└── error/                 ← RepositoryError, RepositoryResult<T> — the errors that cross layers
```

File trees here are kept coarse on purpose — the module structure is the contract, the per-file detail lives in the code.

## Responsibilities

- **Domain models** (`domain/`) — entities and the repository traits behind every persistence contract. Per-protocol events live under `domain/<platform>/<product>/`; cross-protocol concepts (`Pool`, `TokenPrice`, `Signal`, …) sit at the root of `domain/`. Read models used by a single consumer (e.g. `swap_flow` for the flow-imbalance detector) get their own slim module rather than widening an existing trait. A resource's module holds one subject per file: `model.rs` the entity and its parts, `read.rs` what a list reading takes and returns (scope, order, cursor, entry, the total a page carries, page), `repository.rs` the traits; any other subject — a measure over many, a split — its own file.
- **Two-level `DomainEvent`** (`domain/event/domain_event.rs`) — sum type with one outer variant per protocol, delegating to a sub-enum per event kind. `DomainEvent::MeteoraDammV2(MeteoraDammV2Event::Swap(...))` is the canonical shape. Accessors (`pool_address`, `signature`, `timestamp`, `protocol`, `kind`) delegate to the inner sub-enum.
- **Event extraction** (`application/extraction/`) — turns raw Solana transactions into protocol-agnostic `DomainEvent`s. Lives in `application/` rather than `domain/` because it orchestrates an external concern (the Solana transaction shape) into the domain language.
- **Account decoding** (`application/decoder/`) — the counterpart of the above: turns an on-chain account's raw bytes into a `DecodedPoolAccount`, the properties events never carry (mints, base fee, fee split, fee shape; for cp-amm also the price range and the price at the read, the fee collection mode and the liquidity locked for good). The result is split by *who stores it* — `PoolRegistryProperties` for the cross-protocol `pools` registry, `PoolAccountProperties` for that protocol's satellite — each named by the table that owns it — so one read feeds two tables without either repository writing the other's. Dispatches on the account's owning program id — which is what the chain calls its `owner` — via `Protocol::from_program_id`, so callers need not know which protocol they asked for and one client can serve them all. Named for what it does, not for where the bytes came from: they may arrive over JSON-RPC today and over gRPC tomorrow, and nothing here changes. Two guards on every decode, neither redundant: the program id (by dispatch) and the account's Anchor discriminator. They are not defensive — at cp-amm's mint offsets a DLMM `LbPair` holds `reserve_x`/`reserve_y`, valid aligned `Pubkey`s, so an unguarded decode succeeds and writes vault addresses into mint columns. Failure is a typed `PoolAccountRejection`, not a bare `None`: in the only call path the caller asks for accounts of pools it queued itself, so *every* rejection signals a problem — an unindexed program, a missing decoder, the wrong account, or (the one to watch) a truncated account, the signature of an ABI change. `core` does no I/O, so it returns the reason and the caller logs and counts it — the same discipline as `ExtractionOutcome`. An account accepted but read short of a field — an unmapped base-fee mode, or too short for the optional tail — carries the loss in `DecodedPoolAccount::degradations` (`PoolAccountDegradation`), for the same caller to count.
- **Signals domain** (`domain/signals/`) — the write model (`Signal`, `Severity`, and what a value means: the detectors' tags, `SignalValueUnit::of`, `Signal::leans_toward`) and the contracts of the signal engine: the `SignalDetector` trait (see below), the thin `EvalContext` (carries the tick clock, nothing else), `SignalRepository` (write + cooldown lookup) and `SignalFeed` (the API's read side: paginated feed and SSE delta reads). The read model `SignalRecord { id, signal }` exists because the id only exists after insert — it never sits on the write-side `Signal`.
- **Auth domain** (`domain/auth/`) — who calls the API. `api_client/`: `ApiClient` and the rule of its name. `api_key/`: `ApiKey` (its format, parse and SHA-256; `Debug` shows the prefix alone), `ActiveKey` (a hash and its client), `ApiKeyListing`, `ApiKeyFormatError` (one reason per rule), and two contracts — `ApiKeyRepository`, the operator's (create, revoke, list), and `ApiKeyLookup`, the api's read. `ticket/`: `Ticket`, the single-use pass to the live stream (`yogt_<secret>`, its parse and SHA-256; `Debug` shows no secret), and `TicketFormatError`. `credential_text.rs`: the lowercase hex both are written in. Drawing a key's or a ticket's randomness is the caller's: this crate does no I/O.
- **AMM math** (`amm/`) — `sqrt_price_to_price_a_in_b` (Q64.64 spot price; no caller outside its tests until a detector reads a spot price again) and the per-protocol fee conversions. `damm_v2::fee_numerator_to_bps` and `dlmm::base_fee_bps` both answer "what is this pool's base fee in bps", from different on-chain encodings — which is what lets `pools.fee_bps` mean one thing across protocols. `damm_v2::base_fee_numerator_at` answers a different question — "what is it charging *now*" — for the two fee shapes that decay over time: a port of cp-amm's own `fee_time_scheduler` and its Q64.64 `pow`, transcribed from the source rather than the docs, which give an approximate formula and omit both the before-activation branch and the scheduler's expiry.

  ⚠️ **Only one of the two saturates, and its cap is ours, not the chain's.** `dlmm::base_fee_bps` clamps at 1000 bps because its caller has nowhere to put an error (`PoolRegistryProperties::fee_bps` is not an `Option`, and an unresolvable pool would sit at the head of the enrichment queue forever); nothing is lost, since `base_factor` / `bin_step` / `base_fee_power_factor` are persisted raw beside the derived value. The clamp guards against an account lb_clmm should never have accepted — it is **not** a mirror of chain behaviour, which caps `base + variable` at *swap* time without normalising stored parameters.

  `damm_v2::fee_numerator_to_bps` does **not** clamp, and must not: cp-amm's ceiling is a function of the pool's `fee_version` — `MAX_FEE_BPS_V0` is 5000 (50 %) and `MAX_FEE_BPS_V1` is 9900 (99 %), while the 10 % figure is `MAX_FEE_NUMERATOR_POST_UPDATE`, the cap on an *operator update*, not on a pool. Clamping it to 1000 would report 10 % for a legitimate 50 % or 99 % anti-sniper launch pool — the exact pools a fee scheduler concerns and the dashboard highlights — with nothing to signal it: `fee_bps` is an unconstrained `NUMERIC` (baseline §2, deliberately), and the value stays plausible. `fee_numerator_to_bps(990_000_000) == 9900` is asserted in `amm/damm_v2/fee_tests.rs` to keep this readable as a rule rather than an omission.

- **AMM formulas on the dormant path** (`amm/common.rs`, plus `damm_v2::fee_adjusted_amount` / `net_price_impact`) — reserve-ratio spot price, price impact, imbalance and fee-adjusted input. **No caller outside the group, on purpose**: they call each other, nothing else calls them. They model a constant-product AMM over vault totals, which DAMM v2 is not — and the resulting error has **no fixed sign**. In range, a concentrated position acts like a deeper pool than its real reserves suggest, so x·y=k *overstates* impact (17 % against a true 0.9 % on a plausible pool); out of range, vault reserves that back no trade inflate the depth and it *understates*. Which dominates is the pool's liquidity distribution, which these formulas do not have — so the output is neither a floor nor a ceiling. The correct formulation (`ΔA = L(1/√P − 1/√P_max)`) and the full trap are written up under *Détecteur Price impact creep* in the project tracker; each function also carries the warning at its own definition.

⚠️ Same definition, **different upper bound**. `dlmm::max_variable_fee_bps` computes how far a DLMM pool's volatility fee can climb above its floor, from parameters the satellite already stores. On real captured accounts that ceiling runs from ×1 to **×7 the floor**, so two pools at the same `fee_bps` are not interchangeable. The function exists so that claim is asserted against decoded accounts (`tests/pool_account_fixtures.rs`) rather than left as prose. No fee blob is decoded here, and none writes a pool's properties: they come from the on-chain account, decoded in `application/decoder/`. The fee blobs a creation and a fee update carry are decoded beside their wire mirrors (`application/extraction/meteora/damm_v2/fee_parameters.rs`), to serve what one event set — never a pool's state.

  What stayed is `base_fee_kind_from`, which is *meant* to be here: it maps a `BaseFeeMode` discriminant and a period count to a `BaseFeeKind` — a rule, not a layout. A scheduler mode with zero periods is a constant fee, and mode 2 (rate limiter) must not consult the period count at all, because its variant reuses those bytes.
- **Pagination** (`tools/pagination.rs`) — `Page<T>` envelope and the discriminated `Cursor` enum used by every paginated repository method. A keyset cursor is only sound over an **immutable** sort key: a listing sorted on a mutable one must anchor its traversal to a snapshot instant carried by the cursor. Adding a sort column means answering "is it immutable?", not "is it materialized?".
- **The adapter contract** (`application/extraction/conformance.rs`, behind the `test-support` feature) — the expectation every source adapter must satisfy, and the reference transaction it is proven on. This crate states the ordering contract but no longer enforces it: the adapters live in `yog-indexer`, one per source. Without a shared arbiter, two adapters and two independent test suites drift with nothing turning red. It adds no dependency — the reference payloads are hex constants decoded by ten lines rather than by `bs58`, which left this crate with the adapter. With the adapter gone, **no transport dependency remains here at all**: `solana-transaction-status`, unused and pulled in by the default `solana` feature (which now gates only `solana-pubkey`), went with it. That is what makes the no-I/O rule checkable from the manifest instead of taken on trust.
- **Errors** (`error/`) — `RepositoryError` as the boundary type returned by every repository trait. Only the errors that cross layers without belonging to a subject live there: any other error lives beside the subject that produces it, in its own file (`DetectorError`, `PoolAccountRejection`, the extraction's). Adapters convert their internal errors (e.g. `sqlx::Error`) into `RepositoryError` at their public surface.

## `EventExtractor` and `ExtractionDispatcher`

```rust
/// Per-protocol entry point. One implementation per supported protocol.
pub trait EventExtractor: Send + Sync {
    fn program_id(&self) -> Pubkey;
    fn extract_events(&self, tx: &OnChainTransaction) -> ExtractionOutcome;
    fn is_implemented(&self) -> bool;
}

/// Holds one pre-instantiated EventExtractor per protocol and routes
/// on the Protocol enum. yog-indexer depends on this, never on the
/// concrete extractors.
pub struct ExtractionDispatcher {
    damm_v2: MeteoraDammV2,
    dlmm: MeteoraDlmm,        // stub — returns an empty outcome
}
```

The `Protocol` enum has two variants today, so the dispatcher has two fields: a
protocol reaches this match the moment it exists as a variant, well before it
extracts anything. `MeteoraDlmm` implements `EventExtractor` and returns
`ExtractionOutcome::default()` — an empty outcome, not an error, so a DLMM
transaction is indexed as "nothing to record" rather than counted as a failure.

One nuance the adapter introduced: it runs *before* the dispatcher,
so a transaction the adapter refuses — no `blockTime`, an encoding that is not
`Json`, an inner instruction that may be an indexed program's and does not
read, and since 15 September 2026 a response carrying no `meta` or no
`innerInstructions` — is a transaction-level failure for *every* protocol,
including the ones whose extractor reads nothing. The stub never looks at those
fields itself, and that last pair widens the surface: the absence is refused
because it is indistinguishable from an empty transaction, which is exactly what
a stub protocol produces on purpose.
Nothing subscribes DLMM today, so the change of exit path is latent; it becomes
real the day a stub protocol is subscribed ahead of its extractor, and so does
the base58 decoding the adapter does before the stub discards the transaction.

A variant means "a protocol this project indexes", not "a protocol Meteora
ships". DAMM v1 was carried as a third, empty variant until 31 August 2026 and
removed: no extractor, no decoder, no subscription, and no row in any table —
every arm mentioning it existed only to say "not this one". Meteora's other
products are planned, not in the enum; they arrive through the
add-a-protocol recipe.

The trait keeps the per-protocol contract explicit and testable; the enum dispatch is cheap — no `dyn` overhead, no allocation per transaction. This crate holds three of the dispatch points a new protocol touches — `ExtractionDispatcher::extract`, `ExtractionDispatcher::implemented_protocols` beside it, and `decode_pool_account` (`application/decoder.rs`) — and its share of two more: the `event_tables!` list of each on-chain collection's `*Table`, and the per-collection enums (`SwapEvent`, …, `PoolChangeEvent`) — see the [add-a-protocol recipe](../README.md#adding-a-new-protocol).

## `OnChainTransaction` — the neutral input, and its adapters

`core` has no I/O, and it names no transport either. Extraction reads a
`OnChainTransaction`: the coordinate that locates an event (`TransactionPosition` —
signature, block time, slot, and the transaction's index in its slot when the
source provides one) plus the ordered list of inner-instruction payloads, each
with the `Pubkey` of the program it was addressed to. Nothing else. A field
added here is a dependency the extractors gained on their source.

One **adapter** per source fills it, and **none of them lives here**: they are
in `yog-indexer` (see [its README](../indexer/README.md)) — `infra/rpc/`'s
`from_rpc`, beside the fetcher whose response it reads, and `infra/grpc/`'s
`from_grpc`, for a Yellowstone update. `core` has no business knowing who
supplies its transactions. The gRPC adapter is a *sibling module there*, not a
second path through extraction; that is the whole point of the shape.

What stays here is the **contract** — and, because a contract nobody can check
is a wish, the arbiter that checks it: `extraction::conformance` (feature
`test-support`) holds the neutral form of one reference mainnet transaction and
the assertion every adapter runs against it. Same expectation, one place. Its
bytes are hand-written, which is normally the trap this repository knows well;
what saves it is a single test on the JSON-RPC adapter that reaches that
expectation **from the verbatim mainnet fixture**. That test is the pin; delete
it and the module becomes the trap.

Two invariants every adapter owes, both documented on the type itself and
neither optional:

- **the order of `inner_instructions`** — a payload's position, after filtering
  on the emitting program, becomes the persisted `event_index`, part of the
  unique key of every event table. An adapter that reorders does not fail: it
  renumbers rows already stored, and a replay starts inserting duplicates;
- **which payloads it keeps** — permissively, everything it can represent,
  whatever program it targets. Deciding "is this an event" belongs to
  `decode_anchor_event_cpi` downstream. Narrowing shifts every event after the
  dropped one down by one, with the same silent effect. Only ever widen.

What guards them, and how far each guard reaches — because the two are not
witnessed by the same thing:

- `yog-indexer`'s `extraction_oracle_tests` freezes the outcome of all 28 mainnet fixtures —
  events, `event_index`, unknowns, failures — against a committed witness.
  Reversing the instruction groups turns **6** of them red — the 6 whose cp-amm
  payloads actually span more than one group (`claim_position_fee`,
  `close_position`, `initialize_reward`, `lock_position`, `split_position2`,
  `swap_double`). The other 22 emit all their payloads from a single group, so
  no reordering of groups can be observed on them, whatever the corpus size;
- it does **not** witness the sort by group index, because every mainnet fixture
  already arrives in ascending order — delete `sort_by_key` and the whole suite
  stays green. That is what
  `yog-indexer`'s `transaction_adapter::tests::group_order_from_the_source_does_not_change_the_payload_order`
  is for: it hands the groups over reversed and fails without the sort.

Both mutations were run and their reach counted, not assumed. The count matters
as much as the red: `rotate_left(1)`, the first mutation tried, reddens only 2
fixtures — it moves group 0 to the end, so it is invisible unless group 0 itself
carries payloads. A mutation that reddens *something* proves less than one whose
blast radius you have measured.

## Anchor `event_cpi` extraction pipeline

Each Meteora program emits its events via Anchor's `emit_cpi!` mechanism — a self-CPI to an `event_authority` PDA, with a stable wire format:

```
[8 bytes EVENT_IX_TAG][8 bytes event discriminator][borsh payload]
```

where `EVENT_IX_TAG = sha256("anchor:event")[..8]` is the fixed prefix injected by Anchor. The pipeline runs in three stages:

```
whatever the source delivered
        ▼
[yog-indexer]            infra::rpc::transaction_adapter::from_rpc(tx)
        │                one adapter per source, none of them in this crate
        ▼
[anchor_event.rs]        extract_anchor_event_cpis(on_chain_tx, program_id)
        │                keeps the payloads addressed to the program, in order;
        │                the position in that output becomes event_index
        ▼
[damm_v2/events.rs]      match discriminator → DammV2WireEvent, borsh-deserialize
        ▼
[damm_v2/translator.rs]  wire → domain, stamped with the transaction's position;
        │                fee_token_is_a from (collect_fee_mode, trade_direction).
        │                Self-contained — it never reads the transaction: mints
        │                are a pool property, resolved from the account by
        │                yog-context.
        ▼
ExtractionOutcome { events, unknown, failures }
```

Four failure types are distinguished in `ExtractionFailure` and counted as separate metric labels: `AnchorDecode` (a payload shorter than an instruction discriminator, or a tagged one too short to hold an event discriminator), `Borsh` (schema mismatch), `Translation` (invalid enum value), `EventIndexOverflow` (a payload past the last number an `event_index` can hold). A payload of at least 8 bytes that does not start with `EVENT_IX_TAG` is an ordinary instruction to the program, and is skipped without being counted.

## The `SignalDetector` trait

The signal engine's contract lives here so detectors depend only on `core` traits:

```rust
pub trait SignalDetector: Send + Sync {
    /// Stable snake_case tag, persisted verbatim as the `detector` column.
    fn name(&self) -> &'static str;
    /// Evaluation cadence — how often the engine ticks this detector.
    fn interval(&self) -> Duration;
    /// Rolling suppression window per (detector, pool); a higher severity
    /// overrides the suppression.
    fn cooldown(&self) -> Duration;
    /// Recompute from a DB snapshot — stateless between ticks.
    async fn evaluate(&self, ctx: &EvalContext) -> Result<Vec<Signal>, DetectorError>;
}
```

Detectors are batch evaluators: they recompute from the database at each tick (the DB carries the state) and *return* candidate signals — the engine owns persistence and deduplication. See [`crates/signals/README.md`](../signals/README.md) for the runtime side.

## Repository traits

Each domain aggregate that needs persistence declares a repository trait in its module (`domain/<aggregate>/repository.rs`). Per-protocol event repositories follow the same pattern with protocol-prefixed types — `MeteoraDammV2SwapEventRepository` operates on `MeteoraDammV2SwapEvent` and `MeteoraDammV2SwapEventCursor`.

At runtime, the connected Postgres role determines which methods actually succeed: calling `insert` from the api process fails with `permission denied` from Postgres itself, by design (see [Database roles](../README.md#database-roles)). Where a trait's write side and read side have disjoint consumers, the trait is split per consumer — one lens per process, same `Pg*` struct behind both. The write/owning side keeps the `*Repository` name; read lenses are named by intent, from a deliberately small vocabulary:

- **`*Feed`** — a cursor-paginated listing in a fixed order (`SignalFeed` by time, `TokenActivityFeed` by volume, `LiveEventFeed` by id, one table at a time).
- **`*Lookup`** — point reads by key or of a projection (`TokenMetadataLookup`, `TokenPriceLookup`, `NetworkStatusLookup`, `ProtocolActivityLookup`, and the produced resources by scope: `SwapActivityLookup`, `PoolCreationsLookup`, `LiquidityMoveLookup`, `ClaimTotalsLookup`, `PositionFirstDepositsLookup`, `ProtocolTvlLookup`, `DiscoveredTvlLookup`).
- **`PoolCatalog`** — the consultation surface of the pool registry (batch lookup + counts).
- **`PoolAccountResolver`** — context's property-backfill lens, named by its capability.

Don't invent new vocabulary words for future lenses unless none of these fit.

## Conventions and invariants

Documented on the affected types and enforced at construction time:

- **`(token_a, token_b)` is the program's order, not a sort** — `token_a_mint` / `token_b_mint` hold the designation read off the on-chain account, and **nothing anywhere re-orders it**: measured on the local index, 50 of 136 pools have `token_a_mint > token_b_mint`. What it guarantees is internal consistency — amounts, reserves, the mint columns and the direction of `sqrt_price_to_price_a_in_b` all mean the same side — and stability over a pool's life. What it is *not* is a canonical pair key: deduplicating a pair across pools, or joining DAMM v2 to DLMM on "the same pair", needs a key built explicitly. Swap direction lives in the `MeteoraDammV2TradeDirection` enum (`AtoB` | `BtoA`), read against this order.
- **No `protocol` field on per-protocol sub-events** — the protocol identity is encoded by the outer `DomainEvent` variant and by the SQL table name itself.
- **`fee_token_is_a` precomputed** — derived from `(collect_fee_mode, trade_direction)` in the translator, mirroring `cp-amm::FeeMode::get_fee_mode`.
- **Four fee components separated** — `claiming_fee`, `protocol_fee`, `compounding_fee`, `referral_fee` — so detectors can distinguish LP yield from protocol revenue.
- **Lossless `u128` in DB** — `next_sqrt_price` (Q64.64) and `liquidity_delta` are stored as `NUMERIC(39, 0)`; conversion happens in `persistence`, never here.
- **Off-chain decimal prices** — `TokenPrice::price_usd` is a `rust_decimal::Decimal` (infra-neutral, no `sqlx` leak). It carries one invariant the type cannot express on its own: a price must survive coercion to the column's `NUMERIC(38, 18)`, i.e. land in `[5e-19, 1e20)`. `TokenPrice::is_storable` states it (mirroring Postgres's round-half-away-from-zero), and `price_positivity.rs` asserts it agrees with the server at both ends. The test is deliberately *not* `> 0`: a sub-scale price is positive in Rust and becomes zero only on write — and a stored zero is far worse than an absent one, since it multiplies into a plausible number instead of NULL-annihilating and being caught by the `valuation_complete` guards. The two ends are enforced by *different* layers — the `CHECK` of migration 009 below, the column type itself above (`22003`, before any constraint runs) — which is why the Rust filter has to know both: a batch insert is aborted identically by either.
- **Integer signedness follows whoever owns the number** — on-chain quantities are unsigned (`u64` / `u128`), database-produced counts are `i64`. Decided 5 August 2026; the reasoning and the counter-argument are below.
- **Every event carries its position in the chain** — `slot`, `event_index` and `transaction_index` sit on all 19 DAMM v2 event types, assembled once per transaction as an `EventPosition` (see `domain/event/position.rs`) and threaded through the translators. `event_index` numbers the inner instructions of the `OnChainTransaction` addressed to the program — Anchor `event_cpi` or not, decoded or not — which is what lets `(signature, event_index, timestamp)` be a stable unique key: numbering only recognised events would renumber stored rows the day a new discriminator is implemented. The contract that guarantees it is the filter in `extract_anchor_event_cpis` — widen it freely, never narrow it (its doc-comment says why). `transaction_index` is always set on the gRPC path; on the `getTransaction` path it is set only when the provider includes it, `None` otherwise.
- **An insert reports what it did** — event repositories return `InsertOutcome::{Inserted, Skipped}`, not `()`. `ON CONFLICT DO NOTHING` makes "no error" ambiguous, and discarding the difference is how a too-narrow unique key silently dropped 3–8 % of a pool's swaps until the August 2026 audit.

### Integer signedness: why counts are `i64`

On-chain quantities are **unsigned** — `amount_a: u64`, `slot: u64`,
`liquidity_delta: u128` — because the *chain* defines them that way. Carrying
them as `i64` would be a type-level lie, which is why `persistence` converts
through `convert_i64_to_u64` and raises `RepositoryError::Integrity` if a stored
value ever comes back negative.

Counts produced by the database are **`i64`**: `pools_priced`, `observed`,
`pool_count`, `swap_buckets_24h`, `swap_count`. They have no upstream unsigned
truth to preserve — they are born from `COUNT(*)`, which is a `BIGINT`, and
Postgres has no unsigned integer type at all. `u64` would not make them *truer*,
only narrower. Database identities (`id: i64`, from `BIGSERIAL`) follow for the
same reason.

Row types in `persistence` are `i64` regardless, and that part is not a choice:
there is no `Decode<Postgres> for u64`.

⚠️ **The counter-argument is real and was weighed.** An `i64` count arguably
lets the storage type define the domain, which is what the infra-neutrality rule
above forbids in spirit. It was decided against on **5 August 2026** (audit
PR #106): no known defect would have been prevented, the values are bounded by
row counts far below `i64::MAX`, and the "never negative" invariant is already
enforced where it can actually be violated — at the wire boundary, by the web's
`z.number().int().nonnegative()`. Switching would be all nine counters or none;
anything partial puts two conventions in one struct.

## Tests

```bash
cargo test -p yog-core                      # unit tests; the fixture suites run in yog-indexer
cargo test -p yog-core extraction           # extraction only
```

Fixture transactions for the extraction pipeline live under `core/tests/fixtures/` — real mainnet transactions, read by `yog-indexer`'s suites. `EvtUpdateRewardDuration`, `EvtUpdateRewardFunder`, `EvtWithdrawDeadLiquidityReward` and `EvtSetPoolStatus` have none: their tests use fabricated payloads.

### Real pool accounts, and why they earn their place

`tests/fixtures/<protocol>/accounts/` holds real pool accounts as raw base64,
exercised by `tests/pool_account_fixtures.rs`: eleven cp-amm `Pool` accounts
covering every `BaseFeeMode` the program defines and both dynamic-fee values,
and nine DLMM `LbPair` accounts spanning `bin_step` 1..=400 and `base_factor`
0..=40 000 — including a zero-fee pool and pools with and without a dynamic fee.

The DLMM set was not hand-picked: it comes from resolving every account key in
the DLMM transaction fixtures and keeping those owned by lb_clmm at 904 bytes,
so it is drawn from pools we have actually seen.

They exist because **the decoder's synthetic tests cannot catch a wrong offset**:
they build the buffer with the same constants the code reads it with, so both
agree on a lie. Measured, by moving `BASE_FEE_MODE_OFFSET` one byte: the fourteen
synthetic tests stayed green, the real accounts failed immediately. That is the
gap `partner_fee_percent` lived in for months.

The expectations are in the test file, not in the fixtures — the fixtures hold
bytes and provenance only, so reviewing the test means reviewing what we claim
the bytes mean. Each was established outside the decoder: a realized fee rate
computed from swap events, and mints resolving to USDC/SOL. For the cp-amm range,
collection mode and permanent lock, the same offsets read on live accounts matched
each pool's indexed `initialize_pool` and permanent-lock events; the test also holds
every account to what cp-amm allows (a concentrated range inside its bounds, a
compounding pool without one, the price inside the range).

Recapturing is one `getMultipleAccounts` call (`{"encoding":"base64"}`) against
`$POOL_ACCOUNT_URL`. A fixture is a snapshot: a program upgrade that moves a
field turns these red, and that is the intended channel for learning about it.

**One gap is stated rather than hidden.** DLMM's `base_fee_power_factor` is 0 on
every account reachable from our fixtures, so its offset is *consistent with* the
layout but unwitnessed — every fixture would decode identically if the field were
ignored. That is the shape `partner_fee_percent` had. The difference is that
lb_clmm names this one and Meteora's formula documents it, so it is a real field
with no live user rather than a padding byte read by mistake; the arithmetic is
unit-tested on non-zero values, only the *offset* is unproven. A test asserts the
gap still exists, so capturing a pool with a non-zero power factor turns it red
and prompts a direct assertion instead.
