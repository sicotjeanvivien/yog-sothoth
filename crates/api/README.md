# yog-api

Native binary. HTTP server built on axum — exposes the indexed, enriched, and
detected data as JSON endpoints, plus a Server-Sent Events stream for the live
signal feed. Strictly read-only: it connects under the `yog_api` Postgres role,
which has `SELECT` and nothing else.

For the workspace-level picture (dependency graph, conventions, database
roles, the add-an-endpoint recipe), see [`crates/README.md`](../README.md).

---

## Layout

```
api/src/
├── bootstrap/
│   ├── app_state.rs       ← build_app_state() — opens the pool, wires the repositories
│   │                        into the services, and builds the live channels with
│   │                        the pollers it returns, the live slots and the work slots
│   ├── config.rs          ← Config::load() — env-driven
│   ├── key_ring_reload.rs ← reload_key_ring(), the key ring reread every 10 s until the stop
│   └── serve.rs           ← serve() — the server, the live pollers and the key ring, and their stop
├── application/
│   ├── services/          ← cross-protocol services at the root (SignalService,
│   │                        TokenService, NetworkService, IngestionService,
│   │                        AnnouncementService, PoolService, ProtocolCatalogService,
│   │                        WindowsService), one per on-chain event collection
│   │                        (SwapEventService, LiquidityChangeEventService,
│   │                        PoolCreationEventService, PositionChangeEventService,
│   │                        PositionFeeClaimEventService, ProtocolFeeClaimEventService,
│   │                        RewardClaimEventService, RewardChangeEventService,
│   │                        PoolChangeEventService), one per produced resource
│   │                        (SwapActivityService, the tokens' too, PoolCreationsService,
│   │                        LiquidityMoveService, LiquidityTurnoverService,
│   │                        PositionChangeCountsService, ClaimTotalsService,
│   │                        PositionFirstDepositsService, RotationRunService,
│   │                        ProtocolTvlService, DiscoveredTvlService),
│   │                        and period.rs, the frozen period the produced ones and
│   │                        WindowsService read over
│   ├── live.rs            ← LiveSource, what a table streamed on /api/live answers
│   ├── live/poller.rs     ← LivePoller, one per source
│   ├── live/pollers.rs    ← LivePollers, all of them as one task
│   ├── live/channels.rs   ← LiveChannels, one broadcast per topic
│   ├── live/watermark.rs  ← LiveWatermark, where a poller stands in its table
│   ├── live/signals_source.rs ← SignalsSource (enriches once, feeds the signals' broadcast)
│   ├── live/event_source.rs   ← EventSource, one table of an event collection
│   ├── cache.rs           ← SharedCache (moka) and its named CachePolicy per use
│   ├── work_slots.rs      ← WorkSlots, the slots of the expensive database work
│   ├── auth/key_ring.rs   ← KeyRing, every active API key in memory
│   ├── auth/ticket_registry.rs ← TicketRegistry, the tickets issued and not yet used, in memory
│   ├── auth/credential.rs ← identify() and identify_ticket(), the client an `Authorization`
│   │                        value names, or Unauthorized
│   ├── metrics.rs         ← the Prometheus series, served on :9000
│   ├── pool_pairs.rs      ← PoolPairs, the token pair of a batch's pools in two reads at most; Paired
│   ├── enriched_token.rs  ← one token side of a pool, identity only
│   └── enriched_signal.rs ← signal + embedded token pair of its pool
├── http/
│   ├── handlers/          ← one folder per collection, one file per cut (swaps/list.rs,
│   │                        swaps/totals.rs, tvl/reading.rs…); a resource with a single
│   │                        cut is a file (signals.rs); its router tests beside it
│   ├── dto/request/       ← query/path DTOs, validated before any DB call
│   ├── dto/response/      ← wire shapes, decoupled from the domain
│   ├── dto/schema.rs      ← the wire forms the contract names (UnsignedDecimal, Count…)
│   ├── tests/contract.rs  ← test-only: the OpenAPI document, as committed in openapi.json
│   ├── tests/{mounted_routes,measures,event_lists,path_entities}_tests.rs
│   │                      ← test-only: the router over several resources, by subject
│   ├── cursor.rs          ← the base64/JSON codec, and encode_cursor dispatching each
│   │                        Cursor to its list
│   ├── cursor/            ← one file per list, named after the core cursor it carries
│   │                        (pool.rs, event.rs for the nine on-chain collections…):
│   │                        its wire format, its encoding, its decoder; live.rs, the
│   │                        position of a live connection
│   ├── middleware.rs      ← CORS, security headers, request-id tracing
│   │                        (middleware/tracing.rs), capacity bounds
│   │                        (middleware/capacity.rs), every
│   │                        error as Problem Details (middleware/problem_details.rs),
│   │                        who calls (middleware/authentication.rs, require_api_key.rs,
│   │                        ticket_authentication.rs)
│   ├── state.rs           ← AppState — what every handler reads through `State`
│   └── error.rs           ← ApiError, IntoResponse (RFC 9457, 503 + Retry-After)
├── testing.rs             ← test-only: the head of testing/, re-exporting what the tests read
├── testing/               ← test-only: one file per mock or fixture, named after it;
│                            the parts of one whole share a file (router.rs,
│                            counters.rs, frozen_hours.rs…)
└── main.rs
```

Services compose repository reads and return domain types; handlers map them
onto response DTOs and encode their cursors (`http/cursor/`). Handlers are pure
async functions taking axum extractors and returning `Result<Json<T>, ApiError>`.
`AppState` holds the services and the few runtime handles the router and the
handlers read (live signals' broadcast, live and work slots, health probe, stop
token) — `Clone` is cheap. The services take repositories as `Arc<dyn Trait>`,
so a service test swaps a `Pg*` repository for a mock from `testing/`.

### Where a service goes

A service sits under `services/<protocol>/<product>/` only when its repository,
params and result are irreducibly that product's. Everything else stays at the
root, **including services whose only data source today is DAMM v2**.

The test is reach, not current content. A cross-protocol service must not name
a protocol in its constructor: that is how a neutral type accretes one
protocol's vocabulary, which is what the `pools` table shed into its satellite
(`meteora_damm_v2_pool_properties`, §8 of `001_baseline.sql`) and what the layout
above keeps out of the service layer.

The one place the read path matches on a protocol is `ProtocolResponse`
(`http/dto/response/protocols/protocol_response.rs`): its `From<domain::Protocol>` is exhaustive
with no wildcard arm, so adding a variant breaks the build there.

### Where a DTO goes

`http/dto/request/` and `http/dto/response/` follow one rule throughout:

- **Name.** A response type ends in `Response`. An enum takes the name of the
  domain type it translates (`domain::FreshnessStatus` →
  `FreshnessStatusResponse`), so the two never share a name — without the
  protocol prefix when its response has none.
  `every_schema_is_a_response_or_a_wire_form` fails on a schema of the
  contract named otherwise. On the request side, `*Request` is what a route
  takes once validated, `*Params` the raw query string it parses, `*Param` an
  enum of one of its parameters, named like the parameter a client writes
  (`severity` → `SeverityParam`, `sort` → `SortParam`): its module says which
  route it belongs to. When one parameter takes several sets of values, the name says
  the set: `window` (and `offset`, a window back) is `WindowParam`, `DayWindowParam`,
  `WeekWindowParam` or `MeasureWindowParam`, `interval` `IntervalParam` or
  `ReadingIntervalParam`.
- **Place.** One type per file. A response lives in the folder of its resource,
  named like its path (`response/swaps/`, `response/tvl/`), whose root file declares
  its files and re-exports what the handlers read; a file there drops the resource's
  prefix, its type keeps it (`tvl/by_token.rs` holds `TokenTvlResponse`,
  `swaps/event.rs` `SwapEventResponse`), and the item of a list it leaves nameless is
  `item.rs` (`pools/item.rs` holds `PoolResponse`). A row of a measure is not a part: the
  protocols combined sit beside a protocol's row (`swaps/total.rs`,
  `swaps/protocol_activity.rs`). A resource with a single response is a file at its
  name, its parts in the folder of that name (`liquidity_changes.rs`). A request follows
  its path the same way, its file named like its route (`request/tokens/{get,list,prices}.rs`,
  `request/swaps/by_token.rs`, `request/signals.rs`), its `*Params` and `*Param` parts of
  it; what several resources share sits at the top (`list_events.rs`,
  `measure_window_params.rs`, `series_params.rs`). A part lives in its owner's
  folder, one level deep; a response part's file drops the owner's prefix, its
  type keeps it (`announcements/kind_response.rs` holds `AnnouncementKindResponse`).
  The parts of a protocol's block all sit flat in the block's folder
  (`position_changes/event/meteora_damm_v2_response/split_amounts_response.rs`).
  A part several share lives with the one it is about, and the others reach
  it through it, under its type's name: `signals/severity_response.rs`,
  `tokens/embedded_token_response.rs`, the dynamic fee in `pool_creations/`; when it
  is about none of them, in their common parent (`protocol_claim_totals.rs`). The query of `GET /api/signals` and its
  pagination are parts of `signals/`, the one resource that reads them.
- **Visibility.** Each item and field declares the reach it has. A field is
  private unless something outside its file builds or reads it — the handlers
  build `PageResponse` and the readiness types, `ListSignalsRequest::parse`
  reads `SignalsParams`. `pub(super)` is for what only its folder and that
  folder's tests use, `pub(in crate::http::dto::response)` for a part other
  responses reach, `pub(crate)` for what the handlers see. A part an enum variant
  carries takes the reach of that enum.
- **Conversions** live with the type they build, and a behaviour two DTOs
  share is written once, in their common parent: `logo_uri` in `tokens.rs`,
  `parse_address` in `request.rs`.
- **Tests** of a part go in its owner's file, `<side>/tests/<owner>_tests.rs`;
  in a resource's folder, `<resource>/tests/<file>_tests.rs`. A test of several types
  goes to their common parent: `tests/tokens_tests.rs`, `tests/protocols_combined_tests.rs`.

**Not yet following these rules:**

- Types that drop their resource's prefix: `TokenActivityResponse`,
  `TokenActivityPageResponse` and `PreviousVolumeResponse` (`swaps/`),
  `RunSplitSeriesResponse` (`rotation_runs/`), `ProtocolDiscoveredTvlResponse`
  (`pool_discoveries.rs`).
- Parts whose type drops its owner's prefix: those of the DAMM v2 blocks, named
  `MeteoraDammV2…`; `TvlReadingResponse` (`tvl/change/`), `RotationRunsFirstHourResponse`
  (`rotation_runs/protocol_totals/`), `PriceProviderResponse` (`tokens/price/`).

## Endpoints

Every route below takes a key, but the probes, the four open routes
(see [Authentication](#authentication)) and the live stream, which takes a ticket.

| Method | Path | Description |
|---|---|---|
| `GET` | `/healthz` | Liveness — 200 OK, no DB roundtrip |
| `GET` | `/readyz` | Readiness — pings the DB; 503 with per-check detail when it fails |
| `GET` | `/api/network` | The chain's latest slot as the probe saw it, the probe's `getSlot` latency, when it was observed |
| `GET` | `/api/ingestion` | Our ingestion's freshness (`live` / `delayed` / `stale`) and its last indexed event |
| `GET` | `/api/windows` | Every window, the shortest first: its bounds, `open`, `opensAt` and `late`, without reading a measure over it |
| `GET` | `/api/signals` | Paginated signal feed (`triggered_at DESC, id DESC`; `?severity=` filter); each item embeds its pool's token pair (`tokenA`/`tokenB`, `EmbeddedTokenResponse`), says what its value counts (`valueUnit`) and, on a flow imbalance, which token its swaps mostly take from the pool (`leansToward`) |
| `POST` | `/api/auth/tickets` | A ticket for the key's client, `{ticket, expiresAt}`: it opens one connection to the live stream, once, within 30 s; `401` without a key (see [Tickets](#tickets)) |
| `GET` | `/api/live?topics=signals` | SSE: the new items of the topics named, every protocol (see [The live stream](#the-live-stream)); a ticket |
| `GET` | `/api/live/protocols/{protocol}?topics=signals` | The same, the protocol's only |
| `GET` | `/api/protocols` | A page of every protocol of the domain, in the domain's order, and `poolsSeen` over all of them: observed by this build or not, pools seen — the catalogue, live; forward-only cursor |
| `GET` | `/api/protocols/{protocol}` | The protocol's entry of the catalogue |
| `GET` | `/api/pools`, `/api/protocols/{protocol}/pools`, `/api/tokens/{mint}/pools` | A page of pools, the most recently first seen first, forward-only cursor refused (400) under another list: identity, the token pair embedded, and the state now — last event, reserves, the value of each side and their TVL (`pool_current_tvl`); 404 for a mint without metadata |
| `GET` | `/api/pools/{pool}` | The pool of the lists, and the properties of its protocol under the protocol's name (`meteoraDammV2`: fee shares, base-fee kind, the fee its curve charges now); 404 for a pool unknown |
| `GET` | `/api/tokens` | A page of tokens, the most recently first fetched first, each as `/api/tokens/{mint}`, forward-only cursor |
| `GET` | `/api/swaps`, `/api/protocols/{protocol}/swaps`, `/api/pools/{pool}/swaps` | A page of swaps, the most recent first, ties by signature then event index, over `?window=` (`24h` at the root and under a protocol, `7d` at most under a pool): direction, amounts and reserves after in raw units, and the protocol's own fields under its name (`meteoraDammV2`: price after, fees and their token) |
| `GET` | `/api/liquidity-changes`, `/api/protocols/{protocol}/liquidity-changes`, `/api/pools/{pool}/liquidity-changes` | A page of liquidity added and removed, as the swaps: kind, amounts, reserves after, position, owner, the pool's pair (`tokenA`/`tokenB`, as the signals); `meteoraDammV2.liquidityDelta` |
| `GET` | `/api/pool-creations`, `/api/protocols/{protocol}/pool-creations` | A page of pool creations, as the swaps: mints and creator, the pair it creates (`tokenA`/`tokenB`, its mints from the event); `meteoraDammV2`, the payer, price range and first price, liquidity, activation, fee and pool modes, amounts deposited, and `fees`, the fee parameters, decoded on read (`null` when the bytes do not decode) |
| `GET` | `/api/position-changes`, `/api/protocols/{protocol}/position-changes`, `/api/pools/{pool}/position-changes` | A page of positions opened, closed, locked and split, as the swaps, every kind in one list, the pool's pair; the change under the protocol's name, tagged by `kind` (`meteoraDammV2`: `open`, `close`, `vesting_lock`, `permanent_lock`, `split`, each with its own fields) |
| `GET` | `/api/position-fee-claims`, `/api/protocols/{protocol}/position-fee-claims`, `/api/pools/{pool}/position-fee-claims` | A page of fees claimed by the positions, as the swaps: position, owner, fees A and B, the pool's pair |
| `GET` | `/api/protocol-fee-claims`, `/api/protocols/{protocol}/protocol-fee-claims`, `/api/pools/{pool}/protocol-fee-claims` | A page of protocol fees claimed, as the swaps: amounts A and B, the pool's pair |
| `GET` | `/api/reward-claims`, `/api/protocols/{protocol}/reward-claims`, `/api/pools/{pool}/reward-claims` | A page of rewards claimed by the positions, as the swaps: position, owner, reward mint and index, amount, the pool's pair |
| `GET` | `/api/reward-changes`, `/api/protocols/{protocol}/reward-changes`, `/api/pools/{pool}/reward-changes` | A page of rewards set up, funded, changed and withdrawn, as the position changes, the pool's pair (`meteoraDammV2`: `initialize`, `fund`, `duration_change`, `funder_change`, `ineligible_withdrawal`, `dead_liquidity_withdrawal`) |
| `GET` | `/api/pool-changes`, `/api/protocols/{protocol}/pool-changes`, `/api/pools/{pool}/pool-changes` | A page of pool status and fee changes, as the position changes, the pool's pair (`meteoraDammV2`: `status`, the raw byte; `fees`, the operator and what the update changes, each field `unchanged` or set, decoded on read (`null` when the bytes do not decode)) |
| `GET` | `/api/tokens/{mint}/prices` | A page of the token's prices over `?window=`, the most recent first; the window ends at the first page, whose start the cursor carries, refused (400) for another mint; 404 for a mint without metadata |
| `GET` | `/api/tokens/{mint}` | Token metadata + latest price (200 with `price: null` if no price yet) |
| `GET` | `/api/announcements` | A page of every announcement, the latest start first, ties by id: kind, severity, message, link, window, and `status` — `upcoming`, `open` or `closed` at the request; `?status=` keeps one; forward-only cursor, refused (400) under another status |
| `GET` | `/api/swaps/totals` (`?offset=`), `/series` | Per protocol, the swaps over `?window=`, then per bucket: swaps, volume, fees and their shares — LP, protocol and referral sum to the fees, all known or all null — pool-hours and the valued ones; the totals with the distinct pools that swapped. A DAMM v2 row adds `meteoraDammV2`, its LPs' fees claimed and compounded, which sum to `lpFeesUsd`, each `null` over an hour written before they were measured; neither `total` nor `bucketTotals` carries it (rule 6) |
| `GET` | `/api/protocols/{protocol}/swaps/totals`, `/series` | The same, the protocol's own |
| `GET` | `/api/pools/{pool}/swaps/totals`, `/series` | The same for one pool, without the protocol nor the distinct pools; 404 for a pool unknown |
| `GET` | `/api/swaps/by-token` | Tokens by volume over `?window=`, every protocol summed, identity embedded, forward-only cursor refused (400) under another window; a swap counts for both its tokens |
| `GET` | `/api/pool-creations/totals`, `/series`, and under `/api/protocols/{protocol}/` | Per protocol, the pools created over the window, then per bucket. A DAMM v2 row adds `meteoraDammV2.locks`, its pools by the lock their creation transaction put on their starting liquidity — `none`, `vesting`, `permanent`, `both` — which sum to `pools`, each locked kind with the median share locked of the liquidity the transaction put in (removals aside), a vesting's with the median time from the creation to its last release (`null` without one: a slot-counted schedule has no instant); `total` does not carry it (rule 6) |
| `GET` | `/api/protocols/{protocol}/pool-creations/by-creator` | A page of the protocol's creators over the window, the most pools first, ties by address: their pools and those of each lock kind; forward-only cursor that keeps its first page's end, refused (400) under another protocol or window, or once that end is over an hour behind; empty while the facts do not cover the window; `meteora_damm_v2` only, the one protocol whose births are written (400 otherwise); on `1h`, read from the events, a late creation can move a creator between two pages |
| `GET` | `/api/protocols/{protocol}/liquidity-moves/totals`, `/series` | The protocol's liquidity created, added and removed, valued, with its moves valued, and on `totals` the distinct owners of its moves; its `coveredSince` is the liquidity's |
| `GET` | `/api/protocols/{protocol}/position-changes/totals`, `/series` | The positions the protocol opened, locked (vesting or permanent), split and closed over the window, then per bucket, one count per event; over the last hour, counted on the events themselves |
| `GET` | `/api/protocols/{protocol}/position-first-deposits/totals`, `/series` | The first deposits of the positions the protocol opened in a pool that already existed, over the window, then per bucket: deposits, the valued ones, the mean and the median of their value (`null` when none is valued); its `coveredSince` is the first whole hour whose first deposits were written, the first tranche over the last hour |
| `GET` | `/api/protocols/{protocol}/position-fee-claims/totals`, `/series`, `/api/protocols/{protocol}/reward-claims/totals`, `/series` | The fees, or the rewards, the positions claimed over the window, then per bucket: claims, the valued ones, their value and the distinct owners; its `coveredSince` is the first whole hour whose claims were valued, the first tranche over the last hour |
| `GET` | `/api/protocols/{protocol}/rotation-runs`, `/api/pools/{pool}/rotation-runs` | A page of the rotation runs started in the window, through the last tranche written: pool and its tokens' symbols, start, end, volume, first hour's volume, extinct; `?sort=volume` (default) or `at`, forward-only cursor that keeps its first page's end, refused (400) under another list; empty while the rotation does not cover the window |
| `GET` | `/api/protocols/{protocol}/rotation-runs/totals` | The runs started in the window, their distinct pools, those still in progress, their median and p90 duration, their volume, and `firstHour`: the runs whose first hour ended before the window did, their volume and its part in that hour, `null` while none did (always over `1h`) — through the last tranche written; its `coveredSince` is the first tranche whose rotation was measured |
| `GET` | `/api/protocols/{protocol}/rotation-runs/series` | The protocol's volume by `interval`, split by its runs, `splitSince` the first instant they split a bar from: in them and outside them (never under 0), both `null` on a bar the runs do not cover whole or with an hour not valued |
| `GET` | `/api/protocols/{protocol}/liquidity-moves`, `/api/pools/{pool}/liquidity-moves` | A page of the valued moves (creations, additions, removals), their pool's token symbols embedded, the lock their transaction puts on a position (`none`, `vesting`, `permanent`, `null` before measured), `?kind=create|add|remove` to keep one kind, `?sort=amount` (default) or `at`, forward-only cursor that keeps its first page's end, refused (400) under another list, kind or window, or once that end is over an hour behind; empty while the protocol's liquidity does not cover the window |
| `GET` | `/api/liquidity-turnover/totals`, `/api/protocols/{protocol}/liquidity-turnover/totals` | Per protocol and in `total`, the volume over the window divided by the last TVL reading, whose hour its rows say (`tvlAt`), with the volume's coverage; `null` without a volume or a TVL above 0 |
| `GET` | `/api/tvl`, `/api/protocols/{protocol}/tvl` | Per protocol, the last TVL reading at or before `asOf`, its `at` said. A DAMM v2 row adds `meteoraDammV2`, its liquidity locked — permanent and vesting, the pools locked and those not valued, the first vesting observed — on every form of `tvl`, `null` on a reading made before it was measured, or whose locked reading had not succeeded by then or was lost |
| `GET` | `/api/tvl/series`, `/api/protocols/{protocol}/tvl/series` (`interval=1h`, its only step) | Per protocol, the reading of every hour measured from the window's start |
| `GET` | `/api/tvl/totals`, `/api/protocols/{protocol}/tvl/totals` | Per protocol, the last reading, the one exactly a window before it (`null` when not measured, when the last is not at `asOf`, or over `1h`), the part the pools discovered in the window hold at the last, and the change without it, `null` as soon as one term is |
| `GET` | `/api/protocols/{protocol}/tvl/by-token` (`?sort=tvl\|locked`) | A page of the protocol's tokens at its last reading (`at`): the valued sides of their pools, the part locked (`null` for a protocol without locks, or when none of its locked pools is valued), their pools; `total`, the protocol's own reading; `coveredSince`, the first vesting observed. A cursor of a reading replaced since is refused (400) |
| `GET` | `/api/protocols/{protocol}/vesting-unlocks` (`?window=24h\|7d\|30d`, `?sort=time\|amount`) | A page of what the vesting locks release within the window after `asOf`, the instant of the last reading: one row per position and instant, the pool's pair, the liquidity in L and its value at the reading's prices (`null` for a pool not valued); `coveredSince`, the first vesting observed. A slot-counted schedule has no instant and is not listed. A cursor of a reading replaced since is refused (400). Only DAMM v2 has locks: for another protocol `asOf` is `null`, as before a first reading |
| `GET` | `/api/pool-discoveries/totals`, and under `/api/protocols/{protocol}/` | Per protocol, the pools first seen in the window without their birth observed, and what they hold at the last reading |
| `GET` | `/api/protocols/{protocol}/signals`, `/api/pools/{pool}/signals` | The signals of one protocol or one pool, paginated as `/api/signals`, `?severity=` |

**What yog-analytic computes** — the measures (`…/totals`, `…/series`, `/api/swaps/by-token`, `pool-creations/by-creator`),
the TVL readings (`/api/tvl`, `/api/protocols/{protocol}/tvl`) and the `liquidity-moves` and
`rotation-runs` lists, at the root, under a protocol or under a pool; not the catalogue, the
pools, the tokens, the on-chain event lists nor the signals, read live — is read from
yog-analytic's tables over one frozen period (`liquidity-turnover/totals` divides two such
reads, the swaps' volume by the last TVL reading), built in `period.rs`: the window
ends at the close of the last frozen hour, `asOf`, the same for every route (a window of
future events starts there), and
no read counts an open hour. Each response carries `asOf`, `coveredSince`, the first
hour of the facts, and `from` when it is read over a window: a total whose window starts before
it returns no row rather than a partial sum; a series returns the buckets the facts
hold whole. Inside the coverage, an hour without a fact counts 0: the protocol's, written so
by yog-analytic for each protocol it measures; a pool's, read so from the hour of its
`first_seen_at`, a fact before it kept. The TVL is each protocol's last measure by that hour, its `at` said,
with the part of it held by the pools discovered in each window, measured with it;
`tvl/totals` pairs the last reading with the one a window before it and with that part, and
serves the change without it.
The liquidity is measured from a later hour than the swaps, its own start: its
`liquidity` is `null` on a total, a bucket or a ranking of moves whose window starts
before it, rather than a partial sum.
The tokens are the exception to one read of the frozen hours: their span ends at
the hour of the ranking read with them, which each freeze rewrites whole — a
cursor carries that hour, and one taken before a freeze is refused (400).
The last hour (`window=1h`) is the other: it ends at the last tranche written, read on each
measure's facts by tranche — the pools' tranches, the moves, the claims, and for the creations
and the position changes the events themselves — covered from the later of the first tranche
still held and the measure's own start; its `poolHours` count pools × tranches; a cursor of its
tokens carries that end, refused (400) once the hour has moved.

## What a route may return

These rules hold for every `/api` route. The routes that do not follow them yet are listed
at the end of this section.

1. **A route serves a resource of the data**, of one of four kinds, named in kebab-case, a
   collection in the plural:
   - **on-chain events**, what the chain emits, as indexed: `swaps`, `liquidity-changes`,
     `pool-creations`, `position-changes`, `position-fee-claims`, `protocol-fee-claims`,
     `reward-claims`, `reward-changes`, `pool-changes`;
   - **business resources**, the entities of the domain and their state, observed on the chain
     or fetched from a provider: `protocols`, `pools`, `tokens`, and a token's `prices`;
   - **produced resources**, what we compute from the first two: the measures (rule 4),
     `tvl`, `pool-discoveries`, `liquidity-moves`, `liquidity-turnover`, `rotation-runs`, `vesting-unlocks`,
     `position-first-deposits`, `signals`;
   - **service resources**, the state and the messages of the service: `network` and
     `ingestion`, singletons each at `/api/<singleton>`, `windows`, the closed list of the windows, unpaginated,
     and `announcements`.

   A name says what is observed, never an image or a category (`activity`, `stats`,
   `metrics`, `analytics`). An on-chain collection takes the name of the on-chain event
   family it gathers (`initialize_pool` → `pool-creations`, `EvtLiquidityChange` →
   `liquidity-changes`); a produced one names what it observes: `tvl`, the value deposited, a
   reading at an instant; `liquidity-moves`, the liquidity brought by the pool creations,
   added or removed, valued; `liquidity-turnover`, how many times the liquidity deposited changed hands over a window;
   `rotation-runs`, a pool's tranches whose quoted reserve turned
   over at least once, no more than 30 min apart, with the tranches between them;
   `vesting-unlocks`, the liquidity a vesting lock releases at an instant;
   `position-first-deposits`, the first deposit of each position opened in a pool that already
   existed, valued.
2. **Three path forms for a request**: `/api/<collection>`, every protocol;
   `/api/<collection>/{id}`, one item; `/api/<entities>/{id}/<collection>`, the collection
   restricted to that entity (`/api/protocols/meteora_damm_v2/swaps`). **Two for the live
   stream**, under its own prefix (rule 5): `/api/live`, every protocol;
   `/api/live/<entities>/{id}`, one entity. **One for an access**, under its own prefix
   (rule 12): `/api/auth/<entities>`. An entity is always in the path, never a filter
   parameter. An identifier is a key of the data — a base58 key, a protocol name, a signal's
   or an announcement's id — and never a reserved word (rule 4) nor `live`.
3. **A collection returns its items**, cursor-paginated (`Page<T>`: `?limit=`, 50 by default,
   200 at most), with `?window=` when it is read over one and `?sort=` when it has more than
   one order; a measure and `tvl` return the rows of rule 4. A collection not paginated yet is
   listed below. A parameter may filter on an attribute of the items (`?severity=`), never
   name an entity. Every item of a collection shared by several protocols carries its
   protocol.
4. **A measure is a collection followed by a cut**, a reserved word that ends the path:
   - `totals`, the whole window: one row per protocol at the root, under an entity its own.
     `swaps`, `tvl`, `pool-creations` and `liquidity-turnover` add `total`, the protocols combined at the root
     as under one: a figure unknown in one row is unknown, `null` without a row; the turnover's is every
     volume over every TVL reading, not a sum of its rows;
   - `series`: the same rows, one per bucket, unpaginated, the window bounding them. Without
     `interval`, the window's own step — `5m` over `1h`, `1h` over `24h`, `6h` over `7d`, `1d` over
     `30d` — and the response says it (`interval`); named, `5m` cuts `window=1h` only, which is cut
     at `5m` only, and `6h` cuts `window=7d` only. A bucket ends on `asOf`'s grid; one that starts
     before `coveredSince` is absent. `swaps/series` over every protocol or under one adds `bucketTotals`, one row per
     bucket: a USD field sums the protocols that know it, `null` if none does;
   - `by-token`, `by-pool`, `by-owner`, `by-creator`: one row per token, pool, owner or creator
     address, summed over the path's scope (every protocol at the root), a ranking paginated as a
     collection.

   Every measure has both cuts, over `window=1h|24h|7d|30d`, but three the data does not serve
   so: `liquidity-turnover`, without a `series`; the TVL, read once an hour, whose `series` is `interval=1h` and starts at a day, its `totals`
   over `1h` being the last reading alone; and the pools discovered, measured over a day, a week and a month only, without a
   `series`. A request outside what a route serves is refused, 400 for a value outside its
   closed list, 404 for a route that does not exist; the same error is the same message on
   every route, never words of a measure's own.

   A measure's row is not an item: it carries a protocol only where it is cut by protocol.
   An hour observed without a fact is a row or a bucket at 0; an absent one says only that it
   is not covered, that the protocol is not measured, or that the pool was not yet seen.

   `tvl` is a reading at an instant, never a sum over a period, read at the root (one per
   protocol) and under a protocol (its own), with four forms only: `/tvl`, the last reading
   at or before `asOf`, its instant (`at`) said, without a window; `series?interval=1h`, the
   readings of the window, one per hour measured, each at its hour's close; `totals`, from the reading a
   window before the last to the last, with the change between them — a change is not a sum — and
   over `1h` the last reading alone, with no start, no discovered part and no change;
   `by-token` (under a protocol) and `by-pool` (not served yet), ranked at that last reading, without a window. Every response of what `yog-analytic`
   computes carries the instant it reflects (`asOf`), its coverage (`coveredSince`), and its
   window when it is read over one.
5. **The live stream has its own prefix, `/api/live`**, apart from the requests: an SSE
   connection stays open where a request gets one answer, and the prefix says it before
   anything else. `/api/live?topics=…` for every protocol, `/api/live/<entities>/{id}?topics=…`
   for one entity (`/api/live/pools/{pool}?topics=signals`, not served yet); `topics` names the collections it
   streams, one connection for them all: the on-chain events and `signals`, never another.
   Each message keeps its own shape.
6. **Every field of a response completes the name of its route.** The route reads as a
   sentence ("the swaps of the DAMM v2 protocol over 24 h, in totals") and each field is an
   attribute of it. A field that needs another name to describe itself belongs to another
   route. A response embeds the *identity* of another resource (the symbol and logo of a
   signal's tokens), nothing else: neither its state nor its measures. A field that exists in
   one protocol only goes in a block named after it. The runs' bars carry the volume they split:
   "the volume, split by the runs".

   A token's symbol and name are the chain's, byte for byte: they can carry characters a
   browser does not draw, a right-to-left override included, and a client that prints them
   as is can show one token under another's symbol.
7. **A response does not mix what is read live and what `yog-analytic` computes.**
   - Live: what is read as it was written — the on-chain events, the business resources and
     their current state (reserves, price, a pool's current TVL), the service resources,
     fresh to the second; the signals, produced by `yog-signals`, once their detector has run.
   - Computed: everything `yog-analytic` writes — the measures, `tvl`, the collections it
     values or draws — fresh to a few minutes.
   - Mixed, the slower makes the other unavailable, and a response can no longer state the
     age of what it holds.
   - The boundary is the nature of the data, not today's cost: a measure over a window is
     computed, even if it would count fast live.
   - A computed response embeds the identity of what it measures: an identity does not age
     and costs nothing. The reverse is forbidden.
8. **A measure is read from `yog-analytic`'s tables**, never from a view that values at
   read time. That is what holds the delay whatever the window.
9. **The form rules stay as they are** — cursor pagination, Problem Details, camelCase,
   RFC 3339 — written once, in the contract.
10. **The contract is written once, on the server, and the client derives from it**: an
    OpenAPI document drawn from the Rust types, from which the web's zod is generated
    ([The contract](#the-contract)).
11. **A business rule is served.** A business rule is any decision about the data: what a figure
    means; which data to read for it (route, reading, window, coverage); when a figure is available
    or not; how figures combine. A client keeps only the display of a response's fields, the
    arithmetic over the fields of one response, and the presentation (format, layout, colours,
    labels, ⓘ). What a route serves, it reads in the contract. The dashboard does not hold to this
    yet in full: what it still decides is being moved here.
12. **An access has its own prefix, `/api/auth`**: obtaining a right to the API is neither reading
    the data nor following it, and the prefix says it before anything else, as `/api/live` says the
    stream. What follows names what the client obtains, a plural in kebab-case (`tickets`), asked
    for with a `POST` and the client's key; it is not a resource of rule 1, and the rules of the
    data (windows, cursors, cuts) do not apply to it.

**What a window says of itself.** Every measure and every list read over a produced period carries `open`, `opensAt` and `late`,
judged in one place. `open`: the service opens this window, its facts covering it whole; it says
what the dashboard may show, not what can be computed, so `30d`, held closed until its reads are
measured on the prod, is `open: false` with `opensAt: null` and still serves its figures on request.
`opensAt`: when it will be covered whole; `null` for a measure not measured yet. A read judges on its own
`coveredSince`; a series of a measure that starts later than the facts (`liquidity-moves`, the claims) on the
facts', as it draws a period it covers in part. `late`: `asOf` is more than 2 h behind on a frozen hour,
30 min on a tranche. An `offset` read is judged at the end it was moved from.

**The window before.** `swaps/totals` over every protocol or under one carries `previous`: whether the
facts cover the window before this one (`covered`), and the volume over it (`volumeUsd`), read on the same
end so a freeze cannot split them. A client computes the change. `previous` is `null` with `offset`.

**Parameters and fields.** `window=24h|7d|30d`, a closed list, 400 otherwise; `offset` for the
previous window. `1h`, the last hour through the last tranche written (through the last frozen hour for the TVL's `totals`), is served by every measure
but the pools discovered and the TVL's `series`, by `swaps/by-token`, and by the `liquidity-moves` and
`rotation-runs` lists; an on-chain collection refuses it (400). For a collection of future events (`vesting-unlocks`), `window` covers the
period after `asOf`, and takes no `offset`. An on-chain collection read live ends its window
at its first page, whose start the cursor carries. The swaps of every pool, at the root and
under a protocol, are served over `24h` only: past a day they are compressed by pool, and
reading every pool in time order decompresses all of them; under a pool, `24h` and `7d`, the
raw swaps' retention. The other on-chain lists, compressed by pool after a week but
hundreds of times fewer, are served over `30d` everywhere: a page past the week
decompresses one chunk of them. `rotation-runs` and its `totals` end at the last tranche
written, its `series` at `asOf`, on the swaps' hours: a run open in an hour not
yet frozen is in the list and not in the bars; its `totals` read a run's first hour only once it ended before the window did: until then, all its volume is in it. A cursor whose window starts past the widest its list serves (an hour of
margin) or after its own key is refused (400). A parameter never changes the shape of a response;
`topics` (rule 5) chooses which messages come, not their shape. `asOf` is the field of the
instant a response reflects. The protocol is written `meteora_damm_v2` everywhere (field,
path); fields in camelCase. A query key a route does not take is refused (400), never ignored:
a filter dropped in silence would answer as if it had been applied.

**Delay.** Every route but the probes and the live stream answers in under
**2 s** in production, network included, at the heaviest its parameters allow,
cold and warm. A route above 2 s in production is a bug.

**Not yet following these rules:**

- `/api/swaps/by-token`: `?sort=` with one order, `volume` (rule 3).
- `/api/protocols/{protocol}/tvl/by-token` and `/vesting-unlocks`: their tables keep the last reading
  written, which precedes the hour's freeze by a few minutes; `tvl` serves the last frozen hour's. Each
  response says its own instant (`at`, `asOf`), and the two can differ until the freeze (rule 4).
- `/api/pool-creations/totals`, `/series`, the same under `/api/protocols/{protocol}/`, with their
  locks, `/api/protocols/{protocol}/pool-creations/by-creator`, and
  `/api/protocols/{protocol}/position-changes/totals`, `/series`: over `window=1h`, counted
  on the on-chain event tables, not read from `yog-analytic`'s (rule 8).
- Collections not paginated: none but `windows`, unpaginated by rule 1.

## The contract

Every `/api` route is mounted by `api_routes` (`http.rs`) with
`.routes(routes!(handler))`, and declared on its handler by `#[utoipa::path]`:
path, parameters, 200 body. Its DTOs derive `ToSchema`. The OpenAPI document
read from that list is committed as [`openapi.json`](./openapi.json), and the
web generates its zod from it — see
[`web/README.md`](../../web/README.md#the-api-contract). The API does not serve
it; the web does, at `/openapi.json` and on its developers page. Its
`info.version` is this crate's version, raised to each release: a web test holds
it to the changelog's latest.

What the derive cannot say is said once:

- **Named wire forms** (`http/dto/schema.rs`): `UnsignedDecimal`,
  `SignedDecimal`, `U128String`, `Count`. A field points at one with
  `#[schema(value_type = …)]`. A `Decimal` has no default form — utoipa's
  `decimal` feature is off — so a `Decimal` field does not compile until it
  names one, signed or not.
- **Closed sets** are API enums built from their domain enum by an exhaustive
  `From`: a variant added to the domain breaks the build there, and a test
  checks that each serialises as the domain's `as_str()`.
- **The finish** (`http/tests/contract.rs`), applied to the whole document: a nullable
  property is required — `null` is written, never omitted, and a key that may be
  absent says `#[schema(nullable = false)]` (a test fails on a
  `skip_serializing_if` without it); every operation declares its failures as
  Problem Details, and its `401` when its security names a scheme; an `int64` (or `u64`) anywhere fails the document, because the generated
  zod would read it as a `BigInt` (point it at `Count`); so does a `$ref` to an
  undeclared schema, which the generator would skip in silence.
- **Integers carry their Rust range**: utoipa's `non_strict_integers` writes a
  `u8`, `u16` or `u32` with its own format (`u-int8`…), never a capped `int32`,
  and the finish gives it the maximum of its width unless it declares a lower one.
- **Refinements** the Rust type does not carry: `min_length = 1`,
  `maximum = 100`, `format = "uri"`. A bound the server validates (`limit`'s
  `maximum = 200`) is written in its `#[param]`, and a test pins it to the constant.

After changing a route or a DTO, regenerate both, and commit them:

```bash
YOG_WRITE_OPENAPI=1 cargo test -p yog-api contract   # rewrites crates/api/openapi.json
cd web && npm run gen:api                             # rewrites web/src/lib/api/schema/
```

`cargo test` fails while `openapi.json` is stale, and the CI `contract` job
regenerates the zod from it and fails on any difference with what is committed. A route
mounted with a literal path — `.route("/api/…")` serves it without a contract —
fails `every_api_route_is_mounted_with_its_contract`.

## The live stream

`/api/live` is the live end of the collections: a route's live form is `/api/live` followed
by its REST path, its topics are the collections under that path, and a message is an item
of its collection (rule 5). `/api/protocols/meteora_damm_v2/signals` is followed on
`/api/live/protocols/meteora_damm_v2?topics=signals`. A topic adds a name to `topics`; a
route is added only for a new kind of entity.

- **One connection carries every topic it names**, and takes one of the `SSE_MAX_STREAMS`
  (200) slots whatever their number; the next one is refused with `503`. See
  [Capacity bounds](#capacity-bounds).
- **`topics` is required.** Missing, empty, a name twice, or a topic not streamed: `400`,
  saying which are. Served: `signals`, and the on-chain event collections but `swaps` —
  `liquidity-changes`, `pool-creations`, `position-changes`, `position-fee-claims`,
  `protocol-fee-claims`, `reward-claims`, `reward-changes`, `pool-changes`. `swaps` is
  refused: dozens a second would drown the page and the API.
- **Each message is named by its topic** (`event: liquidity-changes`), its `data` the
  collection's item (`LiquidityChangeEventResponse`, `SignalResponse`…), with a 15 s
  keep-alive. Amounts are as indexed, in the token's units: no dollar value is streamed
  (rule 7).
- **Its `id` is an opaque cursor**: the id of the last item delivered for each source of the
  connection — `signals`, or one table of a collection, since an id is unique in its table
  only —, base64 over JSON like the pagination cursors. A client keeps it whole and
  reads nothing in it, so a resume by `Last-Event-ID` can be added without changing the
  contract — what the cursor holds may change with it: an id filling a hole comes after a
  higher one, so the last id alone cannot say where to resume. Today no history is replayed and a `Last-Event-ID` sent is not read: after a drop, the
  dashboard marks the gap with a row where events may have been missed.
- **A protocol's connection is filtered by the server**, on the items broadcast: no query
  per connection.
- **One poller per source**, a `LivePoller`, ticks every `API_LIVE_POLL_SECS` (default 3 s)
  and broadcasts on its topic's `tokio::broadcast` channel to every connection on it. A source
  is a table: a collection written in several (`position-changes` in five, `reward-changes` in
  six, `pool-changes` in two) has one poller per table, each with its own watermark, all
  writing into the topic's channel — 19 pollers for DAMM v2, run as one task
  (`LivePollers`). ⚠️ They read one at a time, sharing one slot: they take at most one of the
  pool's 10 connections, which the capacity bounds below count on. A topic's channel holds
  256 messages per table writing in it: a connection lagging past them, or whose source
  closed, is ended, and the client reopens it with a new ticket.
- **A row that does not decode is logged and passed over**, its id counted as read: one bad
  row does not hold its table until it leaves the lookback.
- **A protocol's connection subscribes only to the collections written for it**: a topic none
  of whose tables is the protocol's stays open and silent, without waking a poller.
- **The poller walks its table by id**, the order of insertion: an item stamped before
  another but inserted after still comes. ⚠️ An id is taken at insert, not at commit: a
  slower insert can land below an id already read. The watermark therefore keeps the ids
  it delivered above its floor and waits up to 10 s for a hole under them before passing
  it — a rolled-back insert leaves one for good.
- **It reads a bounded past**: the signals triggered, and the events stamped, within a day.
  The bound keeps the read on the recent chunks (measured on the dump of 2 Nov. 2026: for the
  signals one chunk read, 0.15 ms to anchor, 5 ms a tick; for `meteora_damm_v2_liquidity_events`
  an index-only scan of one chunk, 0.3 ms to anchor and 1.7 ms for 200 rows, cold); an item
  inserted more than a day after its instant is not streamed, and its collection lists it.
- **The watermark is re-anchored at the tip** when someone connects after an idle spell:
  when `receiver_count() == 0` the read is skipped and the watermark dropped, so an idle
  source costs nothing and a returning client gets no burst.
- **Each tick's items are paired once**, in one batch (`PoolPairs`, the same code as the
  paginated lists: the pools, then their mints' metadata, two reads at most), and
  broadcast behind an `Arc`: a connection does no database work. If the pairing fails, the
  items go out with unresolved sides rather than being dropped — delivering them beats
  decorating them.

Poller failures are skip-and-log: a failed tick is logged and the next one proceeds.

## Stopping

SIGTERM or Ctrl-C (`yog_bootstrap::shutdown_signal`) cancels one token, and
`bootstrap::serve` stops the process the way the daemons stop theirs: the
server with axum's `with_graceful_shutdown`, then the live pollers, then the key
ring's reload task, all waited on by `yog_bootstrap::Stop` within `SHUTDOWN_GRACE`,
which names whichever outlives it.

⚠️ **A graceful shutdown alone would not stop this server.** It stops
accepting, then waits for every open connection — and an SSE connection never
ends on its own. The stream reads the same token (`live_sse`, `take_until`)
and closes when it fires; the dashboard reopens it on the next instance, with a
new ticket. Any other request in flight is answered before `serve`
returns: once it does, `main` returns and the runtime takes every connection
task with it.

Before this, the binary installed no signal handler at all. In its container it
is PID 1, and the kernel does not apply a signal's default action to PID 1, so
SIGTERM was ignored and Docker killed it ten seconds later (`Exited (137)`).

## Capacity bounds

One client must not be able to take the API down for everyone. Measured on
25 September 2026, before these bounds, with the dev database: 30 parallel
requests to the pool ranking route, since retired, answered `500` ten times and made a 4 ms route
answer `500` after 5 s; ~500 signal streams got the process OOM-killed under
its production `mem_limit` of 32 MiB.

Each bound is named once in
`src/http/middleware/capacity.rs`:

| Bound | Value | Why |
|---|---|---|
| `STATEMENT_TIMEOUT` | 8 s | Postgres cancels a statement itself (`57014`): cutting the request client-side leaves its statement running |
| `REQUEST_TIMEOUT` | 10 s | A request that has not produced its response is answered `503`. It bounds the response's production, not its body, so the live stream is not cut |
| `WORK_SLOTS` | 6 | All expensive reads share 6 `WorkSlots` on a 10-connection pool: the slow routes — `/api/signals`, `/api/protocols/{protocol}/signals`, `/api/pools/{pool}/signals` — and the cached computation below. With the live pollers' one connection, the light routes always keep 3 |
| `WORK_SLOT_WAIT` | 2 s | How long expensive work waits for a slot before `503` — enough for a page's own burst |
| `SSE_MAX_STREAMS` | 200 | ~20 KiB an open stream; half of `MAX_CONNECTIONS`, so streams never take the connections ordinary requests need |
| `MAX_CONNECTIONS` | 400 | Connections held at once; the next wait in the kernel's accept queue (`CappedListener`). Capping streams was not enough: a burst of connections costs memory even when refused, and the allocator keeps the peak — 1000 at once got the process OOM-killed under 32 MiB with the stream cap in place. The `yog-api` image sets `MALLOC_ARENA_MAX=2`: without it glibc kept each burst's peak in a new arena (29.7 → 49 MiB → OOM over three rounds of 1000 opens); with it, twelve rounds of 1000 opens on the nine topics level off at 16.5 MiB without swap, inside the production `mem_limit` of 64 MiB |
| `IDLE_TIMEOUT` | 30 s | A connection with no byte either way for this long is closed, and its slot comes back. Without it the connection cap was a cheaper outage than the one it prevents: axum's `serve` sets no header-read nor keep-alive timeout, so 400 silent sockets would hold every slot. Both directions count — an SSE client sends nothing, its 15 s ping keeps it alive. It bounds that outage (400 silent sockets: `/healthz` answered after 28 s), it does not remove it for a client that can reach the process directly — in production only Caddy can, and it opens an upstream connection only for a complete request |

And one result is shared rather than bounded: **`/api/protocols`** returns
the same body to every visitor, so it goes through
`SharedCache` (`application/cache.rs`, on `moka`): the first caller of a cold
key computes, the others wait for the same outcome — an error included, and
nothing failed is kept. Each use declares a named `CachePolicy` (time to
live, capacity) in that file: `PROTOCOLS` (30 s, 1 entry) for
`/api/protocols`, which counts every pool ever seen. The capacity, with eviction, is what makes the cache safe on keys
that are not a fixed set.

To cache a new result: add its policy to `cache.rs` with the reason for each
number, hold a `SharedCache` in the service, and take a work slot **inside**
the computation, never around the call.

Its **route** stays outside the `work_slot_limit` middleware; its
**computation** takes a work slot, inside the cache. So the caller that
computes holds a slot and the callers waiting for its value hold none.
Measured with the pool ranking route behind the middleware: 30 parallel calls on a cold
cache gave 24 × `503` for a single computation, each waiter holding a slot.

What this does not do: limit a client by IP or key. That is the edge's job in
production, and the keys' next step (see [Authentication](#authentication)).

## Authentication

A client of the API presents its key in `Authorization: Bearer <key>`, never in
the URL. A key reads `yog_<prefix>_<secret>`: 8 then 64 lowercase hex characters,
the prefix naming it to an operator. Storage keeps its SHA-256 and its prefix
alone (`api_clients`, `api_keys`, migration 052), and only `yog_migrate` writes
them, through `yog-migrate create-api-key`, `revoke-api-key` and
`list-api-keys` ([`persistence/README.md`](../persistence/README.md#api-keys)).
The api reads, and may write nothing; every runtime role reads them too, and a
hash opens nothing without its key.

- **`KeyRing`** (`application/auth/key_ring.rs`) holds every key not revoked, of a
  client not revoked, by hash. It is loaded at start — a failure stops the
  process — and reread every `KEY_RING_RELOAD` (10 s) by a task of `serve`
  (`bootstrap/key_ring_reload.rs`). A key
  the ring does not hold never reaches the database, whatever the number
  presented; the price is that a revocation takes effect within 10 s. A reread
  that fails is logged and counted, and the ring keeps the keys it held — a
  revoked key included, until a reread succeeds. A key is checked when a
  request arrives: a live stream opened with a ticket drawn from it stays open after
  its revocation, and such a ticket still opens one within its lifetime.
- **`authenticate`** (`http/middleware/authentication.rs`) is a *route* layer on
  every `/api` route but the live stream: it runs after routing, so it knows the
  route template, and the probes and an unknown path never reach it. It reads the
  header and counts; `identify` (`application/auth/credential.rs`) decides.

  | `Authorization` | What happens |
  |---|---|
  | absent | anonymous: the request passes, counted `anonymous` — then, off the open routes, refused by `require_api_key` |
  | `Bearer` (any case) and a key the ring holds | its `ApiClient` is attached to the request, which passes |
  | another scheme, a bearer that is no key, a key the ring does not hold | `401` |

- **`require_api_key`** (`http/middleware/require_api_key.rs`), under `authenticate` on
  every REST route but the open ones (`closed` in `api_routes`), refuses a request no key
  has named a client for: `401`.
- **The open routes** answer without a key: `/api/ingestion`, `/api/network`,
  `/api/windows`, `/api/announcements`, the platform's state, mounted in `open`; and the
  probes `/healthz`, `/readyz`, outside both layers. A key sent to an open route is still
  identified, and refused if it opens nothing.
- **A route is closed by default.** The contract asks for `apiKey` on the whole document; a
  route mounted in `open` declares the key optional in its `#[utoipa::path]`,
  `security((), ("apiKey" = []))`: its `401` is a key that opens nothing. A test walks
  every operation of the contract through the router, without a credential, and fails
  wherever a `401` and the contract disagree.

### Tickets

The live stream takes no key: a browser cannot hold one, and the stream's
`SSE_MAX_STREAMS` slots are counted. A client exchanges its key for a **ticket**
at `POST /api/auth/tickets` (rule 12), and opens the stream with it, in
`Authorization: Bearer <ticket>`. A ticket reads `yogt_<secret>`, 64 lowercase
hex characters (`Ticket`, `core`); it names no stream, opens one connection, once,
within `TICKET_LIFETIME` (30 s) of its issue. The answer is `{ticket, expiresAt}`.

- **`TicketRegistry`** (`application/auth/ticket_registry.rs`) holds the tickets
  issued, by hash, with their client, in the process: a restart forgets
  them, as it already cuts every stream, and a second instance of the API would
  not know the first's. `redeem` takes a ticket out as it reads it, so a second
  use finds nothing. Every ticket lives as long, so the order of issue is the
  order of expiry: each issue drops the expired ones from the oldest, up to the
  first still valid. Nothing limits their issue yet.
- **`authenticate_ticket`** (`http/middleware/ticket_authentication.rs`) is the
  live stream's route layer, `identify_ticket` deciding.

  | `Authorization` | What happens |
  |---|---|
  | absent | `401` |
  | `Bearer` and a ticket issued, unused, within its lifetime | the ticket is used up, its client attached; a `400` or a `503` that follows loses it |
  | another scheme, a key, a bearer that is no ticket, a ticket unknown (never issued or used), expired | `401` |

### Refusals

A `401` is Problem Details with `WWW-Authenticate: Bearer`, and reads one text
per credential, whatever the reason:

- a key: ``a valid API key is required: send it as `Authorization: Bearer <key>` ``;
- a ticket: ``a valid ticket is required: request one at `POST /api/auth/tickets` with your API key``.

It says what the route takes, which the contract declares anyway (the `apiKey`
and `ticket` schemes), never why a credential is refused: it does not tell a
revoked key from a forged one, nor a used ticket from one never issued. The
reason is only counted.

The series, on `:9000/metrics` (host-mapped to 9004 in dev, read through
`observe.sh` in production):

| Series | Labels |
|---|---|
| `yog_api_requests_total` | `client` — the client's name, a ticket's on the live stream, or `anonymous` on a REST route; `route` — the route template (`/api/pools/{pool}`) |
| `yog_api_unauthorized_total` | `credential` — `key` or `ticket`; `reason` — `missing`, `scheme`, `malformed`, `unknown` or `expired` (a key presented to the live stream is a `malformed` ticket; an expired ticket an issue has already forgotten is `unknown`) |
| `yog_api_tickets_issued_total` | `client` |
| `yog_api_key_ring_reloads_total` | `outcome` — `reloaded` or `failed` |
| `yog_api_pool_properties_degraded_total` | `protocol`; `reason` — `fee_scheduler_out_of_range` or `fee_scheduler_partly_null`: a pool read whose stored fee curve could not be rebuilt and is served without it. Reads, not rows — one corrupt row counts at every read of its pool. Published at 0 at start |

## Error responses

Errors use [RFC 9457 Problem Details](https://www.rfc-editor.org/rfc/rfc9457),
served as `application/problem+json`:

```json
{
  "type": "about:blank",
  "title": "Bad Request",
  "status": 400,
  "detail": "invalid pool address: foo"
}
```

| Status | `title` | Common causes |
|--------|---------|---------------|
| 400 | `Bad Request` | A query or path that does not parse, an empty value, invalid address, malformed cursor, limit out of range, mutually exclusive params |
| 401 | `Unauthorized` | No key on a closed route, or a credential that opens nothing; carries `WWW-Authenticate: Bearer`, see [Refusals](#refusals) |
| 404 | `Not Found` | Token or pool unknown, a protocol not in the catalogue, no such route |
| 405 | `Method Not Allowed` | A method the route does not serve; carries `Allow` |
| 503 | `Service Unavailable` | Over capacity: no work slot within 2 s, too many open live connections, the request past its deadline, or the database out of connections or past `statement_timeout`. Carries `Retry-After`; see [Capacity bounds](#capacity-bounds) |
| 500 | `Internal Server Error` | DB failure, encoding bug. `detail` is always the generic message; the real cause is logged server-side under a `request_id` correlatable via the `x-request-id` response header |

A parameter absent is not provided; present and empty (`?cursor=`), it is an
invalid value — `400`, like any value that does not parse.

Every `/api` route answers its errors through one layer
(`middleware/problem_details.rs`): any error response that is not already
Problem Details — an extractor's refusal, a wrong method (`405`), a JSON body —
is rewritten with its status and headers kept, and a `5xx` keeps only its
canonical reason as `detail`, its text logged in the request's span. An unknown
route is the router's fallback, an `ApiError::NotFound`. Nothing to do per
route. The probes stand outside the layer: `/readyz` answers its own report.

## Cursor wire format

Pagination cursors are **opaque to clients**: base64 (url-safe, no-pad)
encoding of a JSON-serialized `*CursorWire` struct. Clients pass back the
`nextCursor` (or `prevCursor`) from the previous response without interpreting it. Default
`limit = 50`, hard cap `200`.

## Configuration

```env
DATABASE_URL_API=postgresql://yog_api:...@localhost:5433/yog_sothoth
API_BIND_ADDR=0.0.0.0:5000
API_CORS_ALLOWED_ORIGINS=http://localhost:3000
API_LIVE_POLL_SECS=3
API_METRICS_ADDR=127.0.0.1:9004   # unset: 0.0.0.0:9000, the daemons' port
```

CORS is locked to the configured dashboard origins — the browser calls this
API directly (there is no BFF in front; see [`web/README.md`](../../web/README.md)).
It exposes `x-request-id` and `Retry-After`, the only response headers a browser
reads past the safelisted ones.
The metrics listen on `API_METRICS_ADDR`, `0.0.0.0:9000` when unset, as the
daemons' in their containers; a native run sets it, since the compose daemons
publish `127.0.0.1:9000` on the host.

## Run

```bash
cargo run -p yog-api
curl http://127.0.0.1:5000/healthz
curl -H "Authorization: Bearer <key>" http://127.0.0.1:5000/api/signals | jq
```
