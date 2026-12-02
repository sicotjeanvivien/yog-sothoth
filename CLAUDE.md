# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

Protocol-centric observer of Meteora's on-chain activity on Solana. It subscribes to Meteora program IDs over WebSocket, decodes Anchor `event_cpi` emissions, reconstructs AMM state, and persists it to TimescaleDB. A signal engine runs detectors over that data; an HTTP API and a Next.js dashboard read it. Pools are *discovered* from the transaction stream, not configured upfront — the `pools` table records what was *seen*, not a watchlist.

Six backend processes share one Postgres database and never call each other — all coordination is through the schema: `indexer` (ingest), `context` (token/price/pool-account enrichment), `signals` (batch detectors → `signals` table), `analytic` (values the swaps once per pool and hour into the analytic tables, freezes each closed hour), `api` (axum HTTP + SSE), `archive` (a `pg_dump` every 6 h to an S3 bucket, read-only). The `web` dashboard (Next.js) never touches the DB and has **no BFF**: Server Components and the browser both call the API directly over HTTP (CORS-locked).

## Where the real documentation lives

This file is a map, not the territory. The in-repo READMEs are the authoritative, maintained architecture docs — read them before non-trivial work:

- **`crates/README.md`** — the workspace-level doc: dependency graph, conventions, DB roles, local workflows, and the step-by-step recipes for *Adding a new protocol* and *Adding a new API endpoint*. Follow those recipes verbatim; they list every dispatch point that must change.
- **`crates/<crate>/README.md`** — one per substantial crate (`core`, `persistence`, `bootstrap`, `indexer`, `api`, `context`, `signals`): layout and internals of that crate. When you change a crate, its README is part of the change.
- **`web/README.md`** — the Next.js frontend (direct-API architecture, signal feed, feature flags, i18n).

**Never reference a project-tracking ticket in this repository** — no `.project/…` path, no ticket number, no "this ticket", in code, comments, READMEs, CI files or commit-visible docs. The tracker is a separate private repository: a reader of this code cannot follow the pointer, and every rename there breaks it. Write the reason itself instead (the defect, the measurement still to come, the migration that fixed it). Committed migrations are the one exception, and only because they can never be edited.

## Decisions — absolute rule: stop and ask

The owner decides; Claude asks. No decision is taken alone, however small it looks.

- **A ticket is started only once every question it raises has an answer from the owner.**
  A plan holds no decision taken alone — not even one marked "to be contested": each is
  asked first. Approving a plan does not answer the questions it left open.
- **During implementation, any new question stops the work**: a name (route, variable,
  file, field), a deviation from the approved plan, a constraint found on the way, a review
  finding that needs a choice. Ask, wait for the answer, then resume. Never settle it "for
  the best" and report afterwards.
- **A request is done as worded, nothing more.** A "yes" to one action of a question that
  named several is a yes to that action only.
- **A decision is applied from where the owner took it** — the ticket, the owner's own
  message — never from a summary or from Claude's own earlier proposal.
- A document is never rewritten to justify a deviation: the deviation is reported.

## Comments — absolute rule

A comment says what the code cannot: a trap (why not the obvious way) or an
invariant the types don't show. Nothing else. In a test, it names the mutation
the test is written against.

- **Length:** an item's doc-comment ≤ 3 lines; a trap (⚠️) ≤ 2 lines, next to
  the line it guards; a file or migration header ≤ 5 lines. No exception.
- **Never in a comment:** history ("the first version…", "found in review"),
  dates, measurements, provenance, paraphrase of the code, a fact already
  stated elsewhere. They go in the commit, the PR or the ticket.
- **In review:** a comment is reported only if it is false or breaks this
  rule, and the fix is to delete or shorten it. A first review may add the
  line a gap calls for; the review of a review never adds a comment.
- Applies to Rust, SQL, TypeScript and shell, to what a change adds or
  modifies. Untouched comments are left as they are.

## Commands

All Rust commands run from the repo root. Toolchain is pinned in `rust-toolchain.toml` (don't override it).

```bash
# Build / format
cargo build
cargo fmt --all

# ⚠️ Cargo unifies features PER INVOCATION, so every command in this block that
# passes several crates to one `cargo` call — `cargo build` above, the `clippy`
# and `test` lines below, `test --workspace` — hands each crate the features its
# siblings asked for. A crate that forgot to declare one stays green there.
# Measured 31 Aug 2026: `cargo check -p yog-core` returned 261 errors while
# `--workspace` was green. To reproduce that failure locally:
crates=$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[].name')
n=$(echo "$crates" | grep -c . || true)
[ "$n" -ge 2 ] || echo "⚠️  $n membre(s) — jq absent ? rien n'a été compilé"
solo=""
for p in $crates; do cargo check -p "$p" || solo="$solo $p"; done
[ -n "$solo" ] && echo "❌ ne compilent plus seules :$solo" || echo "✅ $n/$n compilent seules"

# The CI job `check-per-crate` runs this loop with the same two guards, and
# fails the build on either. Neither ends in silence: an empty member list and
# a clean pass both say so out loud, because here they would otherwise look
# alike. Two gaps the job does NOT close: it compiles each crate with its
# DEFAULT features, and it skips test/bench targets — so a feature that only
# an `--all-features` or dev-dependency path needs is still checked in one
# grouped invocation, and still maskable.

# Lint — the nine crates. Every one must be named: clippy only DRIVES the
# packages given with `-p`, so a crate reached as a path dependency is compiled
# but never linted.
cargo clippy -p yog-analytic -p yog-api -p yog-archive -p yog-bootstrap -p yog-core -p yog-context \
    -p yog-indexer -p yog-persistence -p yog-signals --all-targets --all-features -- -D warnings

# Doc links — rustdoc is the only thing that checks them (the CI `check` job
# runs this). `--document-private-items` is required: without it a library's
# private-item docs are skipped, links included. To force a re-check of an
# already-documented crate, touch files that EXIST (`lib.rs` for the libraries,
# `main.rs` for the six binaries): touching a missing `src/lib.rs` creates an
# empty library, which cargo then documents in place of the binary.
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items

# Test — workspace unit tests, DB-free
cargo test --workspace
cargo test -p yog-core extraction          # a single crate / filter
cargo test -p yog-core -- --exact <test>   # one exact test

# ⚠️ Since the adapter moved (31 Aug 2026), `-p yog-core extraction` no longer
# runs the 28-fixture oracle nor the 20 extractor fixture tests: they live in
# `yog-indexer`, beside the adapter that builds their input. Extraction work
# needs BOTH — this can be green while the oracle is red.
cargo test -p yog-indexer                  # the fixture suites and the oracle

# ⚠️ `--all-features` is NOT DB-free: it turns on `integration-tests`, which
# un-gates the DB-backed tests and needs everything the section below does. Its
# total INCLUDES them. `-- --list` compiles every target but runs none, so it
# counts them without Postgres.
cargo test --workspace --all-features

# Integration tests are DB-backed and gated on the `integration-tests` feature
# (`tests/main.rs` is `#![cfg(...)]`-gated, NOT `#[ignore]`d — the runs report
# `0 ignored`, and `--include-ignored` is a no-op here). They need a live Postgres.
#
# `DATABASE_URL` must point at the **admin** role (`yog`), not `yog_migrate`.
# sqlx::test builds a throwaway schema `_sqlx_test` in the maintenance database
# and `yog_migrate` lacks CREATE on it — that is where the failure lands, before
# the missing `rolcreatedb` ever comes into play. The symptom is every one of them
# failing in ~1s on SQLSTATE 42501, "permission denied for database yog_sothoth", which
# reads like a regression and is not one.
#
# The Postgres must run with `timescaledb.max_background_workers = 0` (see
# docker-compose.yml): sqlx::test creates a fresh DB per test whose cagg refresh
# policies (baseline §13) otherwise have the TimescaleDB job scheduler race
# the next test's migration DDL on the shared catalog ("tuple concurrently deleted").
cargo test -p yog-persistence --features integration-tests

# Run a binary natively (see "Local dev" for the DB it expects)
cargo run -p yog-indexer        # or yog-api, yog-context, yog-signals, yog-analytic, yog-archive
cargo run -p yog-persistence --bin yog-migrate   # apply migrations (as yog_migrate)
```

Web (run from `web/`): `npm run dev`, `npm run build`, `npm run lint`, `npm run typecheck`, `npm test` (vitest).

## SQLx offline cache — easy to forget, breaks CI

Queries use `sqlx::query!`/`query_as!` macros validated at compile time against committed snapshots in `crates/persistence/.sqlx/`. The workspace builds with `SQLX_OFFLINE=true`. **After adding or changing any `sqlx::query!` call you must regenerate the cache and commit it**, or the `sqlx-check` CI job fails:

```bash
cd crates/persistence && cargo sqlx prepare -- --all-targets --all-features
```

⚠️ **The trailing flags are not optional.** A bare `cargo sqlx prepare` only compiles the lib and bins, so it never sees the `query!` calls inside `tests/` — and rather than leaving them alone it **deletes their cache entries**. Measured 7 August 2026: the bare form dropped the two `meteora_damm_v2_pool_properties` queries of `tests/pool_properties.rs`. `--all-features` is what un-gates those tests (`integration-tests`); `--all-targets` is what compiles them.

⚠️ **And `sqlx-check` will not catch it.** The CI job runs `cargo sqlx prepare --check -- --tests` (the `Verify .sqlx/ is up to date` step of `.github/workflows/crates.yml`) — no `--all-features`, so `tests/main.rs` stays `#![cfg(…)]`-gated out and those two queries are never expanded. `--check` also tolerates *extra* cache entries, which is why CI is green today with entries it does not verify. So a bare `prepare` sails past `sqlx-check` and surfaces later as an **offline compile error in the `test-integration` job** — a failure far from its cause. Aligning the CI flags with the ones above would close that gap.

## Choosing how to write a query (decided 2026-06; no SeaQuery/ORM)

A query-builder/ORM migration of the persistence layer (SeaQuery et al.) was evaluated and **rejected**: it builds SQL at runtime, losing the `query!` compile-time schema check, and is *worse* on the CTE/LATERAL queries that actually hurt. Pick by query shape instead:

- **Simple / static** → `sqlx::query!` / `query_as!` **inline**. The default. Compile-time checked.
- **Big but static** → prefer a **SQL VIEW** when the query is reusable or decomposable (define it in a migration; the slim `SELECT … FROM <view>` over it stays a checked `query!`). This *reduces and de-duplicates* the SQL, it doesn't just relocate it — e.g. `meteora_damm_v2_swap_events_hourly_priced` (migration 002) factors the per-`(pool, hour)` effective prices of the activity view. If it isn't view-able, use `query_file!("…​.sql")` to move the big SQL into a tooled `.sql` file (still compile-checked).
- **Dynamic** (shape varies from user input — `WHERE`/`ORDER BY`/search) → `QueryBuilder` (runtime, *not* macro-checked → cover with integration tests). Neither `query!`/`query_file!` (need static SQL) nor a VIEW expresses a runtime-variable shape; a VIEW can still be the base table the dynamic query reads. No read takes this shape today: `QueryBuilder` only builds the runtime-sized `VALUES` lists of the batch inserts.

**Perf note:** a plain VIEW gives **no** performance gain — Postgres inlines it, same plan. Choose a VIEW for readability, never for speed. The perf tool is **materialization** (a continuous aggregate or `MATERIALIZED VIEW`), which precomputes at the cost of staleness/refresh — that's what the hourly CAs already do.

## Architecture rules that are enforced, not aspirational

A PR that breaks these is unlikely to be accepted (full list in `crates/README.md` → *Conventions*):

- **Strict one-directional layering.** `core` has no I/O (no Postgres, no axum, no HTTP). `persistence` has no business logic. Binaries do no business logic and no SQL — they wire repositories into the runtime. Dependency graph: binaries → `core` + `persistence` + `bootstrap`; everything → `core`.
- **Repository traits in `core`, `Pg*` impls in `persistence`.** Binaries depend on the trait, never the concrete type.
- **Typed errors at every boundary** (`RepositoryError`, `ApiError`, per-stage indexer errors). A `?` crossing a boundary maps the error explicitly.
- **Skip-and-log over abort-and-die.** Per-event / per-signature failures are logged + counted (Prometheus) and stepped over. Only loop-level failures (closed channel, exhausted semaphore, panic) bubble up and trigger graceful shutdown via the shared `CancellationToken`.
- **Domain types are infra-neutral.** Addresses are `Pubkey`, decimal prices are `rust_decimal::Decimal`. Lossless `u128` becomes `BigDecimal` (`NUMERIC(39,0)`) *only* at the persistence boundary. No `sqlx::types` in `core`.

## Per-protocol "voie 3" — the dominant design decision

Everything is typed per `(platform, protocol, event_kind)`, all the way down: domain events (`MeteoraDammV2SwapEvent`), SQL tables (`meteora_damm_v2_swap_events`), repositories (`PgMeteoraDammV2SwapEventRepository`), and indexer sub-persistors. `DomainEvent` is a **two-level enum**: outer variant per protocol, inner sub-enum per event kind — `DomainEvent::MeteoraDammV2(MeteoraDammV2Event::Swap(..))`.

- Each table holds only columns relevant to its protocol — no NULL columns for incompatible fields, no JSONB blob.
- Cross-protocol reads ("all swaps for a pool") go through SQL **VIEW**s (`swap_events`, `liquidity_events`, …) defined at the bottom of the baseline migration, each a `UNION ALL` with a synthesised `protocol` column. Protocol-specific columns are *not* in the VIEWs — read the underlying table when you need them.
- Adding a protocol touches a short, fixed list of **dispatch points** — one branch or one line each, listed in the table *What stays narrow* that ends the recipe `crates/README.md` → *Adding a new protocol*. Everything else is isolated per-protocol code. Cross-protocol concepts (`Pool`, the `pool_current_state` projection, `TokenMetadata`, `TokenPrice`, `Signal`) stay generic, single-table — but per-protocol *pool properties* live in a satellite table keyed on `pool_address`, never in `pools`.

## Database privilege model

Migrations are **forward-only** (committed migrations never change; no `.down.sql`; rollback = restore from backup). All DDL flows through one binary (`yog-migrate`) under the `yog_migrate` role. Each runtime process connects under its own least-privilege role, enforced by Postgres itself:

| Role | Rights | Process |
|---|---|---|
| `yog_migrate` | DDL, owns schema; the only writer of `api_clients` and `api_keys` | `yog-migrate` |
| `yog_indexer` | writes event tables, `pools`, `pool_current_state`, `network_status`, `observed_slot_ranges` | indexer |
| `yog_api` | writes nothing | api |
| `yog_context` | writes `token_metadata`, `token_last_price`, pool-properties satellites and pool-property columns of `pools`; INSERT-only on `token_prices` | context |
| `yog_signals` | INSERT (append-only) on `signals`; EXECUTE on `yog_cagg_materialization_backlog()` | signals |
| `yog_analytic` | writes the `analytic_*` tables | analytic |
| `yog_archive` | RO on every schema, granted schema by schema by `setup_roles.sql`; writes nothing | archive |

Every runtime role **reads everything** (default `SELECT` in `setup_roles.sql`); the column above is what it may write. `setup_roles.sql` also revokes from `PUBLIC` TimescaleDB's job API and `TEMP` — re-run it after any `ALTER EXTENSION timescaledb UPDATE`, which can restore them.

Consequence: calling `insert` from the `api` process fails with `permission denied` *by design* — the role split is the safety net, not a bug. When you add a table in a migration, add its `GRANT INSERT, UPDATE ... TO yog_indexer;` in the same migration (`SELECT` is covered by default privileges in `setup_roles.sql`).

## Local development

Two workflows (details in `crates/README.md` → *Local development*):

```bash
# A. Docker (easiest) — Postgres only, or the full stack via compose profiles
docker compose up -d                                   # Postgres only
docker compose --profile backend up -d --build         # + migrate/indexer/api/context/signals
docker compose --profile full up -d --build            # + web dashboard

# B. Native cargo (faster inner loop), with Postgres in Docker:
docker compose up -d
cargo run -p yog-persistence --bin yog-migrate -- bootstrap   # roles + migrations + allowlist
cargo run -p yog-indexer
```

**Port gotcha:** the `.env` URLs use `localhost:5433` (the host-side Docker port mapping `5433:5432`). Inside the Docker network the port is `5432` — each compose service rewrites `@localhost:5433/` to `@postgres:5432/` in its `command`. When running natively you talk to `localhost:5433`.

## Observability

The four daemons and the API expose Prometheus metrics on `:9000/metrics` (host-mapped: indexer 9000, context 9001, signals 9002, analytic 9003, api 9004). The API uses RFC 9457 Problem Details (`application/problem+json`) for errors and correlates 500s via the `x-request-id` header. Collection endpoints use opaque base64 cursor pagination (`Page<T>`, default limit 50, hard cap 200).
