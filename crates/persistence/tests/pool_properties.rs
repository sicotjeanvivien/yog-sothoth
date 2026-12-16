//! The pool-properties satellites (baseline §8-§9), their resolution queues, and the
//! pool↔protocol invariant the schema holds.

use super::helpers::pk;
use chrono::{DateTime, TimeZone, Utc};
use rust_decimal::Decimal;
use solana_pubkey::Pubkey;
use sqlx::PgPool;

use yog_core::RepositoryError;
use yog_core::amm::damm_v2::{BaseFeeKind, FeeSchedulerParams};
use yog_core::domain::{
    FeeSchedulerDrop, FieldOutOfRange, MeteoraDammV2PoolAccountProperties,
    MeteoraDammV2PoolPropertiesLookup, MeteoraDlmmPoolAccountProperties, PoolAccountProperties,
    PoolAccountResolver, PoolRegistryProperties, PoolRepository, Protocol,
};
use yog_persistence::{
    PgMeteoraDammV2PoolPropertiesRepository, PgMeteoraDlmmPoolPropertiesRepository,
    PgPoolRepository,
};

fn ts(secs: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(secs, 0).unwrap()
}

/// One pool's cp-amm satellite row, as stored.
#[derive(Debug)]
struct DammV2Row {
    protocol_fee_percent: Option<i16>,
    referral_fee_percent: Option<i16>,
    base_fee_kind: Option<String>,
    has_dynamic_fee: Option<bool>,
    /// How many of the six fee-scheduler columns are set.
    curve_columns: i32,
}

async fn read_properties(pool: &PgPool, addr: &Pubkey) -> Option<DammV2Row> {
    sqlx::query_as::<_, (Option<i16>, Option<i16>, Option<String>, Option<bool>, i32)>(
        "SELECT protocol_fee_percent, referral_fee_percent, base_fee_kind, has_dynamic_fee,
                num_nonnulls(cliff_fee_numerator, number_of_period, period_frequency,
                             reduction_factor, activation_point, activation_type)
           FROM meteora_damm_v2_pool_properties WHERE pool_address = $1",
    )
    .bind(addr.to_string())
    .fetch_optional(pool)
    .await
    .expect("read of the cp-amm satellite failed")
    .map(|r| DammV2Row {
        protocol_fee_percent: r.0,
        referral_fee_percent: r.1,
        base_fee_kind: r.2,
        has_dynamic_fee: r.3,
        curve_columns: r.4,
    })
}

/// One pool's DLMM satellite row, as stored, every column widened to `BIGINT`.
#[derive(Debug)]
struct DlmmRow {
    bin_step: Option<i64>,
    base_factor: Option<i64>,
    base_fee_power_factor: Option<i64>,
    variable_fee_control: Option<i64>,
    max_volatility_accumulator: Option<i64>,
    protocol_share: Option<i64>,
}

async fn read_dlmm_properties(pool: &PgPool, addr: &Pubkey) -> Option<DlmmRow> {
    type Columns = (
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
        Option<i64>,
    );
    sqlx::query_as::<_, Columns>(
        "SELECT bin_step::BIGINT, base_factor::BIGINT, base_fee_power_factor::BIGINT,
                variable_fee_control::BIGINT, max_volatility_accumulator::BIGINT,
                protocol_share::BIGINT
           FROM meteora_dlmm_pool_properties WHERE pool_address = $1",
    )
    .bind(addr.to_string())
    .fetch_optional(pool)
    .await
    .expect("read of the DLMM satellite failed")
    .map(|r| DlmmRow {
        bin_step: r.0,
        base_factor: r.1,
        base_fee_power_factor: r.2,
        variable_fee_control: r.3,
        max_volatility_accumulator: r.4,
        protocol_share: r.5,
    })
}

/// Inserts a bare pool row, as discovery would. `seq` drives `first_seen_at`, so
/// queue order is deterministic.
async fn seed_pool(pool: &PgPool, addr: Pubkey, protocol: Protocol, seq: i64) {
    sqlx::query(
        r#"
        INSERT INTO pools (pool_address, protocol, first_seen_at, last_seen_at)
        VALUES ($1, $2, $3, $3)
        "#,
    )
    .bind(addr.to_string())
    .bind(protocol.as_str())
    .bind(ts(seq * 100))
    .execute(pool)
    .await
    .expect("seed pool failed");
}

/// The cp-amm half alone — what the satellite repository receives.
fn properties_only(base_fee_kind: Option<BaseFeeKind>) -> PoolAccountProperties {
    PoolAccountProperties::MeteoraDammV2(MeteoraDammV2PoolAccountProperties {
        protocol_fee_percent: 20,
        referral_fee_percent: 20,
        base_fee_kind,
        has_dynamic_fee: true,
        fee_scheduler: None,
        sqrt_min_price: None,
        sqrt_max_price: None,
        sqrt_price: None,
        collect_fee_mode: None,
        permanent_lock_liquidity: None,
        pool_activation_type: None,
    })
}

/// The DLMM half alone, with the values read from
/// `HTvjzsfX3yU6BUodCjZ5vZkUrAxMDTrBs3CJaq43ashR` on mainnet.
fn dlmm_properties_only() -> PoolAccountProperties {
    PoolAccountProperties::MeteoraDlmm(MeteoraDlmmPoolAccountProperties {
        bin_step: 1,
        base_factor: 10_000,
        base_fee_power_factor: 0,
        variable_fee_control: 2_000_000,
        max_volatility_accumulator: 100_000,
        protocol_share: 1_000,
    })
}

/// The neutral half — what the registry repository receives.
fn account_core() -> PoolRegistryProperties {
    PoolRegistryProperties {
        token_a_mint: pk(10),
        token_b_mint: pk(11),
        fee_bps: Decimal::new(25, 0),
    }
}

/// One full resolution in the worker's order: satellite first, registry last.
async fn resolve(
    satellite: &PgMeteoraDammV2PoolPropertiesRepository,
    registry: &PgPoolRepository,
    addr: &Pubkey,
    base_fee_kind: Option<BaseFeeKind>,
) {
    satellite
        .set_pool_account(addr, &properties_only(base_fee_kind))
        .await
        .expect("set_pool_account failed");
    registry
        .set_registry_properties(addr, &account_core())
        .await
        .expect("set_registry_properties failed");
}

#[sqlx::test]
async fn a_resolution_fills_the_registry_and_the_satellite(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let satellite = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    let registry = PgPoolRepository::new(pool.clone());

    resolve(&satellite, &registry, &pk(1), Some(BaseFeeKind::Constant)).await;

    let row = sqlx::query_as::<_, (Option<String>, Option<Decimal>)>(
        "SELECT token_a_mint, fee_bps FROM pools WHERE pool_address = $1",
    )
    .bind(pk(1).to_string())
    .fetch_one(&pool)
    .await
    .expect("pool read failed");
    assert_eq!(row.0.as_deref(), Some(pk(10).to_string().as_str()));
    assert_eq!(row.1, Some(Decimal::new(25, 0)));

    let props = read_properties(&pool, &pk(1))
        .await
        .expect("satellite row should have been created");
    assert_eq!(props.protocol_fee_percent, Some(20));
    assert_eq!(props.referral_fee_percent, Some(20));
    assert_eq!(props.base_fee_kind.as_deref(), Some("constant"));
    assert_eq!(props.has_dynamic_fee, Some(true));
}

/// Mutation: a silent no-op, or a row left behind, for an unknown pool.
#[sqlx::test]
async fn set_pool_account_for_an_unknown_pool_writes_nothing(pool: PgPool) {
    let repo = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());

    let result = repo
        .set_pool_account(&pk(99), &properties_only(Some(BaseFeeKind::Constant)))
        .await;

    assert!(result.is_err(), "expected a foreign-key error");
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM meteora_damm_v2_pool_properties")
        .fetch_one(&pool)
        .await
        .expect("count failed");
    assert_eq!(count.0, 0, "the transaction must have rolled back");
}

#[sqlx::test]
async fn list_unresolved_returns_a_freshly_discovered_damm_v2_pool(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let repo = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());

    let unresolved = repo.list_unresolved(100).await.expect("query failed");

    assert_eq!(unresolved, vec![pk(1)]);
}

#[sqlx::test]
async fn list_unresolved_drops_a_pool_once_its_account_is_resolved(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let satellite = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    let registry = PgPoolRepository::new(pool.clone());

    // Both halves: the satellite write alone leaves the registry's mints and fee NULL.
    resolve(&satellite, &registry, &pk(1), Some(BaseFeeKind::Constant)).await;
    let unresolved = satellite.list_unresolved(100).await.expect("query failed");

    assert!(
        unresolved.is_empty(),
        "a resolved pool must leave the queue, else it is re-fetched forever"
    );
}

/// Mutation: one of the five columns left out of the write or of the upsert, or narrowed.
#[sqlx::test]
async fn the_range_and_permanent_lock_round_trip_at_full_width(pool: PgPool) {
    let repo = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let PoolAccountProperties::MeteoraDammV2(mut props) =
        properties_only(Some(BaseFeeKind::Constant))
    else {
        unreachable!("properties_only builds cp-amm properties")
    };
    // A compounding pool's range: no bound, the widest values the account can hold.
    props.sqrt_min_price = Some(0);
    props.sqrt_max_price = Some(u128::MAX);
    props.sqrt_price = Some(1_698_602_818_067_443_507);
    props.collect_fee_mode = Some(2);
    props.permanent_lock_liquidity = Some(45_872_362_771_778_656_017_868_448_399_854);

    repo.set_pool_account(&pk(1), &PoolAccountProperties::MeteoraDammV2(props.clone()))
        .await
        .unwrap();

    let row = sqlx::query_as::<_, (String, String, String, Option<i16>, String)>(
        "SELECT sqrt_min_price::TEXT, sqrt_max_price::TEXT, sqrt_price::TEXT, collect_fee_mode,
                permanent_lock_liquidity::TEXT
           FROM meteora_damm_v2_pool_properties WHERE pool_address = $1",
    )
    .bind(pk(1).to_string())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.0, "0");
    assert_eq!(row.1, u128::MAX.to_string());
    assert_eq!(row.2, "1698602818067443507");
    assert_eq!(row.3, Some(2));
    assert_eq!(row.4, "45872362771778656017868448399854");

    // A later read — the indexer flagged the pool after a permanent lock — replaces the total.
    props.permanent_lock_liquidity = Some(45_872_362_771_778_656_017_868_448_400_000);
    repo.set_pool_account(&pk(1), &PoolAccountProperties::MeteoraDammV2(props))
        .await
        .unwrap();
    let total: (String,) = sqlx::query_as(
        "SELECT permanent_lock_liquidity::TEXT FROM meteora_damm_v2_pool_properties
          WHERE pool_address = $1",
    )
    .bind(pk(1).to_string())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        total.0, "45872362771778656017868448400000",
        "a reread must not keep a stale total"
    );
}

/// A pool never resolved goes before an older pool only flagged for a refresh.
/// Mutation: the queue ordered by `first_seen_at` alone.
#[sqlx::test]
async fn a_newborn_pool_is_served_before_the_flagged_ones(pool: PgPool) {
    let satellite = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    let registry = PgPoolRepository::new(pool.clone());
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    resolve(&satellite, &registry, &pk(1), Some(BaseFeeKind::Constant)).await;
    registry.mark_needs_refresh(&pk(1)).await.unwrap();
    seed_pool(&pool, pk(2), Protocol::MeteoraDammV2, 2).await;

    assert_eq!(satellite.list_unresolved(1).await.unwrap(), vec![pk(2)]);
    assert_eq!(
        satellite.list_unresolved(2).await.unwrap(),
        vec![pk(2), pk(1)]
    );
}

/// A read that cannot give the range leaves the queue like any other.
/// Mutation: a range column added to the predicate, which strands the pool.
#[sqlx::test]
async fn a_pool_read_without_its_range_leaves_the_queue(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let satellite = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    let registry = PgPoolRepository::new(pool.clone());

    // `properties_only` carries no range: an account too short to hold one.
    resolve(&satellite, &registry, &pk(1), Some(BaseFeeKind::Constant)).await;

    assert!(
        satellite.list_unresolved(100).await.unwrap().is_empty(),
        "a pool whose account cannot give the range must not be fetched forever"
    );
}

/// The path a column added to the satellite takes back into the queue: its migration
/// raises the flag. Mutation: `needs_refresh` dropped from the predicate.
#[sqlx::test]
async fn a_pool_flagged_for_a_refresh_is_proposed_again(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let repo = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());

    // Everything resolved but the fee shape, and the flag raised.
    sqlx::query(
        r#"
        UPDATE pools SET token_a_mint = $2, token_b_mint = $3, fee_bps = 25,
                         needs_refresh = TRUE
        WHERE pool_address = $1
        "#,
    )
    .bind(pk(1).to_string())
    .bind(pk(10).to_string())
    .bind(pk(11).to_string())
    .execute(&pool)
    .await
    .expect("seed neutral columns failed");
    sqlx::query(
        r#"
        INSERT INTO meteora_damm_v2_pool_properties
            (pool_address, protocol_fee_percent, referral_fee_percent)
        VALUES ($1, 20, 20)
        "#,
    )
    .bind(pk(1).to_string())
    .execute(&pool)
    .await
    .expect("seed satellite failed");

    let unresolved = repo.list_unresolved(100).await.expect("query failed");

    assert_eq!(
        unresolved,
        vec![pk(1)],
        "a flagged pool must be re-proposed so its satellite can be back-filled"
    );
}

/// The plan of a queue read, with sequential scans priced out: a small table would hide the index.
async fn plan_of_queue(pool: &PgPool, explain: &'static str, protocol: Protocol) -> String {
    let mut conn = pool.acquire().await.expect("acquire failed");
    sqlx::query("SET enable_seqscan = off")
        .execute(&mut *conn)
        .await
        .expect("SET failed");
    let plan: Vec<String> = sqlx::query_scalar(explain)
        .bind(100_i64)
        .bind(protocol.as_str())
        .fetch_all(&mut *conn)
        .await
        .expect("EXPLAIN failed");
    plan.join("\n")
}

/// Mutation: a column added to the read's filter and not to the index's predicate, or the
/// satellite joined back.
#[sqlx::test]
async fn the_damm_v2_queue_reads_pools_through_its_index(pool: PgPool) {
    let plan = plan_of_queue(
        &pool,
        concat!(
            "EXPLAIN ",
            include_str!(
                "../src/repositories/meteora/damm_v2/pool_properties/unresolved_pools.sql"
            )
        ),
        Protocol::MeteoraDammV2,
    )
    .await;

    assert!(
        plan.contains("pools_unresolved_by_protocol_first_seen"),
        "{plan}"
    );
    assert!(!plan.contains("_pool_properties"), "{plan}");
}

/// Mutation: as for the cp-amm queue.
#[sqlx::test]
async fn the_dlmm_queue_reads_pools_through_its_index(pool: PgPool) {
    let plan = plan_of_queue(
        &pool,
        concat!(
            "EXPLAIN ",
            include_str!("../src/repositories/meteora/dlmm/pool_properties/unresolved_pools.sql")
        ),
        Protocol::MeteoraDlmm,
    )
    .await;

    assert!(
        plan.contains("pools_unresolved_by_protocol_first_seen"),
        "{plan}"
    );
    assert!(!plan.contains("_pool_properties"), "{plan}");
}

/// Mutation: `EXCLUDED` instead of `COALESCE` on `base_fee_kind`, which would erase a
/// known kind when this build cannot map the account's mode.
#[sqlx::test]
async fn an_unmappable_fee_mode_does_not_erase_a_known_kind(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let repo = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());

    repo.set_pool_account(&pk(1), &properties_only(Some(BaseFeeKind::RateLimiter)))
        .await
        .expect("first resolution failed");
    repo.set_pool_account(&pk(1), &properties_only(None))
        .await
        .expect("second resolution failed");

    let props = read_properties(&pool, &pk(1))
        .await
        .expect("row should exist");
    assert_eq!(
        props.base_fee_kind.as_deref(),
        Some("rate_limiter"),
        "an unknown mode must leave the previously known kind standing"
    );
}

/// Mutation: `p.protocol` dropped from the queue — a pool it can never decode would
/// be proposed every cycle, forever.
#[sqlx::test]
async fn list_unresolved_never_returns_a_pool_of_another_protocol(pool: PgPool) {
    // The foreign pools are the oldest, so without the filter they head the queue.
    seed_pool(&pool, pk(1), Protocol::MeteoraDlmm, 1).await;
    seed_pool(&pool, pk(3), Protocol::MeteoraDammV2, 3).await;
    let repo = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());

    let unresolved = repo.list_unresolved(100).await.expect("query failed");

    assert_eq!(
        unresolved,
        vec![pk(3)],
        "only the DAMM v2 pool is resolvable by the cp-amm account source"
    );
}

/// With a batch smaller than the foreign pools, the DAMM v2 pool must still be reached.
#[sqlx::test]
async fn list_unresolved_is_not_starved_by_older_foreign_pools(pool: PgPool) {
    for seq in 1..=5 {
        seed_pool(&pool, pk(seq as u8), Protocol::MeteoraDlmm, seq).await;
    }
    seed_pool(&pool, pk(50), Protocol::MeteoraDammV2, 99).await;
    let repo = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());

    let unresolved = repo.list_unresolved(2).await.expect("query failed");

    assert_eq!(
        unresolved,
        vec![pk(50)],
        "the DAMM v2 pool must be reached despite five older foreign pools \
         and a batch of 2"
    );
}

#[sqlx::test]
async fn the_dlmm_satellite_round_trips_every_column(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDlmm, 1).await;
    let repo = PgMeteoraDlmmPoolPropertiesRepository::new(pool.clone());

    repo.set_pool_account(&pk(1), &dlmm_properties_only())
        .await
        .expect("set_pool_account failed");

    let props = read_dlmm_properties(&pool, &pk(1))
        .await
        .expect("row should exist");
    assert_eq!(props.bin_step, Some(1));
    assert_eq!(props.base_factor, Some(10_000));
    assert_eq!(props.base_fee_power_factor, Some(0));
    assert_eq!(props.variable_fee_control, Some(2_000_000));
    assert_eq!(props.max_volatility_accumulator, Some(100_000));
    assert_eq!(props.protocol_share, Some(1_000));
}

/// Mutation: a column one width narrower — the top of a `u16` / `u32` must survive.
#[sqlx::test]
async fn the_dlmm_satellite_round_trips_the_top_of_each_unsigned_range(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDlmm, 1).await;
    let repo = PgMeteoraDlmmPoolPropertiesRepository::new(pool.clone());

    let extreme = PoolAccountProperties::MeteoraDlmm(MeteoraDlmmPoolAccountProperties {
        bin_step: u16::MAX,
        base_factor: u16::MAX,
        base_fee_power_factor: u8::MAX,
        variable_fee_control: u32::MAX,
        max_volatility_accumulator: u32::MAX,
        protocol_share: u16::MAX,
    });
    repo.set_pool_account(&pk(1), &extreme)
        .await
        .expect("set_pool_account failed");

    let props = read_dlmm_properties(&pool, &pk(1))
        .await
        .expect("row should exist");
    assert_eq!(props.bin_step, Some(i64::from(u16::MAX)));
    assert_eq!(props.base_factor, Some(i64::from(u16::MAX)));
    assert_eq!(props.base_fee_power_factor, Some(i64::from(u8::MAX)));
    assert_eq!(props.variable_fee_control, Some(i64::from(u32::MAX)));
    assert_eq!(props.max_volatility_accumulator, Some(i64::from(u32::MAX)));
    assert_eq!(props.protocol_share, Some(i64::from(u16::MAX)));
}

/// Mutation: a `COALESCE` on a DLMM column — an `update_fee_parameters` must take effect.
#[sqlx::test]
async fn a_second_dlmm_resolution_overwrites_every_column(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDlmm, 1).await;
    let repo = PgMeteoraDlmmPoolPropertiesRepository::new(pool.clone());

    repo.set_pool_account(&pk(1), &dlmm_properties_only())
        .await
        .expect("first resolution failed");
    let updated = PoolAccountProperties::MeteoraDlmm(MeteoraDlmmPoolAccountProperties {
        bin_step: 1,
        base_factor: 20_000,
        base_fee_power_factor: 0,
        variable_fee_control: 0,
        max_volatility_accumulator: 0,
        protocol_share: 2_000,
    });
    repo.set_pool_account(&pk(1), &updated)
        .await
        .expect("second resolution failed");

    let props = read_dlmm_properties(&pool, &pk(1))
        .await
        .expect("row should exist");
    assert_eq!(props.base_factor, Some(20_000), "the new fee must land");
    assert_eq!(
        props.variable_fee_control,
        Some(0),
        "a dynamic fee turned off must actually turn off — 0 is a value, not a \
         missing one"
    );
}

/// Mutation: a resolver writing, or silently ignoring, another protocol's payload.
#[sqlx::test]
async fn each_resolver_rejects_the_other_protocols_payload(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDlmm, 1).await;
    seed_pool(&pool, pk(2), Protocol::MeteoraDammV2, 2).await;
    let dlmm = PgMeteoraDlmmPoolPropertiesRepository::new(pool.clone());
    let damm = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());

    dlmm.set_pool_account(&pk(1), &properties_only(Some(BaseFeeKind::Constant)))
        .await
        .expect_err("the DLMM resolver must refuse a cp-amm payload");
    damm.set_pool_account(&pk(2), &dlmm_properties_only())
        .await
        .expect_err("the cp-amm resolver must refuse a DLMM payload");

    assert!(
        read_dlmm_properties(&pool, &pk(1)).await.is_none(),
        "a rejected payload must leave no row behind"
    );
    assert!(read_properties(&pool, &pk(2)).await.is_none());
}

/// Each queue proposes only its own pools, in both directions.
#[sqlx::test]
async fn each_queue_proposes_only_its_own_protocol(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    seed_pool(&pool, pk(2), Protocol::MeteoraDlmm, 2).await;

    let damm = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    let dlmm = PgMeteoraDlmmPoolPropertiesRepository::new(pool.clone());

    assert_eq!(
        damm.list_unresolved(100).await.expect("query failed"),
        vec![pk(1)],
        "the cp-amm queue must not see the DLMM pool"
    );
    assert_eq!(
        dlmm.list_unresolved(100).await.expect("query failed"),
        vec![pk(2)],
        "the DLMM queue must not see the cp-amm pool"
    );
}

/// Five older cp-amm pools and a batch of two must not keep the DLMM pool out.
#[sqlx::test]
async fn the_dlmm_queue_is_not_starved_by_older_cp_amm_pools(pool: PgPool) {
    for seq in 1..=5 {
        seed_pool(&pool, pk(seq as u8), Protocol::MeteoraDammV2, seq).await;
    }
    seed_pool(&pool, pk(50), Protocol::MeteoraDlmm, 99).await;
    let repo = PgMeteoraDlmmPoolPropertiesRepository::new(pool.clone());

    let unresolved = repo.list_unresolved(2).await.expect("query failed");

    assert_eq!(
        unresolved,
        vec![pk(50)],
        "the DLMM pool must be reached despite five older cp-amm pools and a \
         batch of 2"
    );
}

#[sqlx::test]
async fn a_resolved_dlmm_pool_leaves_its_queue(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDlmm, 1).await;
    let satellite = PgMeteoraDlmmPoolPropertiesRepository::new(pool.clone());
    let registry = PgPoolRepository::new(pool.clone());

    satellite
        .set_pool_account(&pk(1), &dlmm_properties_only())
        .await
        .expect("set_pool_account failed");
    assert_eq!(
        satellite.list_unresolved(100).await.unwrap(),
        vec![pk(1)],
        "the satellite write alone leaves the mints and fee NULL"
    );

    registry
        .set_registry_properties(&pk(1), &account_core())
        .await
        .expect("set_registry_properties failed");

    assert!(
        satellite.list_unresolved(100).await.unwrap().is_empty(),
        "a fully resolved pool must leave the queue"
    );
}

#[sqlx::test]
async fn a_dlmm_write_for_an_unknown_pool_fails(pool: PgPool) {
    let repo = PgMeteoraDlmmPoolPropertiesRepository::new(pool.clone());

    repo.set_pool_account(&pk(99), &dlmm_properties_only())
        .await
        .expect_err("an unknown pool must violate the foreign key");
}

use super::helpers::sqlstate;

/// `23503` — foreign_key_violation.
const FOREIGN_KEY_VIOLATION: &str = "23503";
/// `428C9` — cannot insert into a `GENERATED ALWAYS` column.
const GENERATED_ALWAYS: &str = "428C9";

/// A dependent row cannot carry a protocol the registry disagrees with. ⚠️ Raw SQL:
/// the repositories would exercise their own guards, not the constraint.
#[sqlx::test]
async fn a_dependent_row_cannot_disagree_with_the_registry(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDlmm, 1).await;
    seed_pool(&pool, pk(2), Protocol::MeteoraDammV2, 2).await;

    let err = sqlx::query(
        "INSERT INTO meteora_damm_v2_pool_properties (pool_address, protocol_fee_percent) \
         VALUES ($1, 20)",
    )
    .bind(pk(1).to_string())
    .execute(&pool)
    .await
    .expect_err("a cp-amm property row for a DLMM pool must violate the composite key");
    assert_eq!(sqlstate(&err), FOREIGN_KEY_VIOLATION, "{err:?}");

    let err = sqlx::query(
        "INSERT INTO meteora_dlmm_pool_properties (pool_address, bin_step) VALUES ($1, 1)",
    )
    .bind(pk(2).to_string())
    .execute(&pool)
    .await
    .expect_err("a DLMM property row for a cp-amm pool must violate the composite key");
    assert_eq!(sqlstate(&err), FOREIGN_KEY_VIOLATION, "{err:?}");

    // `pool_current_state` writes its own `protocol`: the one place the labels could differ.
    let err = sqlx::query(
        "INSERT INTO pool_current_state \
             (pool_address, protocol, last_event_at, last_event_kind, last_signature, \
              reserve_a, reserve_b, last_slot, last_event_index) \
         VALUES ($1, $2, NOW(), 'swap', 'sig', 0, 0,1,0)",
    )
    .bind(pk(1).to_string())
    .bind(Protocol::MeteoraDammV2.as_str())
    .execute(&pool)
    .await
    .expect_err("a state row labelled cp-amm for a DLMM pool must violate the composite key");
    assert_eq!(sqlstate(&err), FOREIGN_KEY_VIOLATION, "{err:?}");
}

/// A writer cannot name the satellite's `protocol`, and so cannot talk around the
/// composite key. `428C9` alone tells a generated column from an absent one.
#[sqlx::test]
async fn the_satellite_protocol_column_cannot_be_written(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;

    let err = sqlx::query(
        "INSERT INTO meteora_damm_v2_pool_properties (pool_address, protocol) VALUES ($1, $2)",
    )
    .bind(pk(1).to_string())
    .bind(Protocol::MeteoraDammV2.as_str())
    .execute(&pool)
    .await
    .expect_err("a generated column must reject even the value it would compute");
    assert_eq!(sqlstate(&err), GENERATED_ALWAYS, "{err:?}");
}

/// The constraint seen from the repository: a refused write surfaces as
/// [`RepositoryError::Conflict`]. A foreign payload is `each_resolver_rejects_the_other_protocols_payload`.
#[sqlx::test]
async fn a_resolver_write_onto_a_foreign_pool_is_refused_by_the_schema(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDlmm, 1).await;
    seed_pool(&pool, pk(2), Protocol::MeteoraDammV2, 2).await;
    let damm = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    let dlmm = PgMeteoraDlmmPoolPropertiesRepository::new(pool.clone());

    let err = damm
        .set_pool_account(&pk(1), &properties_only(Some(BaseFeeKind::Constant)))
        .await
        .expect_err("a cp-amm payload on a DLMM pool must be refused by the database");
    assert!(
        matches!(err, RepositoryError::Conflict(_)),
        "a foreign-key violation must map to Conflict, got {err:?}"
    );

    let err = dlmm
        .set_pool_account(&pk(2), &dlmm_properties_only())
        .await
        .expect_err("a DLMM payload on a cp-amm pool must be refused by the database");
    assert!(matches!(err, RepositoryError::Conflict(_)), "got {err:?}");

    assert!(read_properties(&pool, &pk(1)).await.is_none());
    assert!(read_dlmm_properties(&pool, &pk(2)).await.is_none());
}

/// Once a dependent row exists, the registry can no longer relabel the pool.
#[sqlx::test]
async fn a_pools_protocol_cannot_change_under_a_satellite_row(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let satellite = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    satellite
        .set_pool_account(&pk(1), &properties_only(Some(BaseFeeKind::Constant)))
        .await
        .expect("set_pool_account failed");

    let err = sqlx::query("UPDATE pools SET protocol = $2 WHERE pool_address = $1")
        .bind(pk(1).to_string())
        .bind(Protocol::MeteoraDlmm.as_str())
        .execute(&pool)
        .await
        .expect_err("relabelling a pool must be refused while a satellite row references it");
    assert_eq!(sqlstate(&err), FOREIGN_KEY_VIOLATION, "{err:?}");
}

/// Mutation: a satellite foreign key without `ON DELETE CASCADE`, leaving orphan rows.
#[sqlx::test]
async fn deleting_a_pool_still_cascades_to_its_dependents(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    seed_pool(&pool, pk(2), Protocol::MeteoraDlmm, 2).await;
    let damm = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    let dlmm = PgMeteoraDlmmPoolPropertiesRepository::new(pool.clone());
    damm.set_pool_account(&pk(1), &properties_only(Some(BaseFeeKind::Constant)))
        .await
        .expect("set_pool_account failed");
    dlmm.set_pool_account(&pk(2), &dlmm_properties_only())
        .await
        .expect("set_pool_account failed");
    sqlx::query(
        "INSERT INTO pool_current_state \
             (pool_address, protocol, last_event_at, last_event_kind, last_signature, \
              reserve_a, reserve_b, last_slot, last_event_index) \
         VALUES ($1, $2, NOW(), 'swap', 'sig', 0, 0,1,0)",
    )
    .bind(pk(1).to_string())
    .bind(Protocol::MeteoraDammV2.as_str())
    .execute(&pool)
    .await
    .expect("a state row agreeing with the registry must be accepted");

    sqlx::query("DELETE FROM pools")
        .execute(&pool)
        .await
        .expect("delete failed");

    assert!(read_properties(&pool, &pk(1)).await.is_none());
    assert!(read_dlmm_properties(&pool, &pk(2)).await.is_none());
    let orphans: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM pool_current_state")
        .fetch_one(&pool)
        .await
        .expect("count failed");
    assert_eq!(orphans.0, 0, "the state projection must cascade too");
}

/// The indexer raises the flag without writing a value, the pool comes back, the
/// refresh lowers it.
#[sqlx::test]
async fn the_refresh_flag_puts_a_resolved_pool_back_in_the_queue(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let satellite = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    let registry = PgPoolRepository::new(pool.clone());

    resolve(&satellite, &registry, &pk(1), Some(BaseFeeKind::Constant)).await;
    assert!(
        satellite.list_unresolved(100).await.unwrap().is_empty(),
        "a resolved pool must be out of the queue to begin with"
    );

    registry
        .mark_needs_refresh(&pk(1))
        .await
        .expect("mark_needs_refresh failed");

    assert_eq!(
        satellite.list_unresolved(100).await.unwrap(),
        vec![pk(1)],
        "a flagged pool must be proposed again even though no column is NULL"
    );

    resolve(
        &satellite,
        &registry,
        &pk(1),
        Some(BaseFeeKind::RateLimiter),
    )
    .await;

    assert!(
        satellite.list_unresolved(100).await.unwrap().is_empty(),
        "the refresh must lower the flag"
    );
    let props = read_properties(&pool, &pk(1))
        .await
        .expect("row should exist");
    assert_eq!(props.base_fee_kind.as_deref(), Some("rate_limiter"));
}

/// Mutation: the satellite write lowering the flag — a registry failure after it would
/// drop a half-refreshed pool from the queue.
#[sqlx::test]
async fn only_the_registry_write_lowers_the_flag(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let satellite = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    let registry = PgPoolRepository::new(pool.clone());

    resolve(&satellite, &registry, &pk(1), Some(BaseFeeKind::Constant)).await;
    registry.mark_needs_refresh(&pk(1)).await.unwrap();

    satellite
        .set_pool_account(&pk(1), &properties_only(Some(BaseFeeKind::Constant)))
        .await
        .expect("set_pool_account failed");

    assert_eq!(
        satellite.list_unresolved(100).await.unwrap(),
        vec![pk(1)],
        "the pool must stay queued until the registry write lands"
    );
}

#[sqlx::test]
async fn set_pool_account_does_not_touch_the_registry(pool: PgPool) {
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let satellite = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());

    satellite
        .set_pool_account(&pk(1), &properties_only(Some(BaseFeeKind::Constant)))
        .await
        .expect("set_pool_account failed");

    let row = sqlx::query_as::<_, (Option<String>, Option<Decimal>)>(
        "SELECT token_a_mint, fee_bps FROM pools WHERE pool_address = $1",
    )
    .bind(pk(1).to_string())
    .fetch_one(&pool)
    .await
    .expect("pool read failed");
    assert_eq!(
        row.0, None,
        "the registry's mints are not this repo's to write"
    );
    assert_eq!(row.1, None, "nor its fee_bps");
}

/// Mutation: a swapped pair among the curve's same-typed integers, or a `COALESCE` that
/// keeps a stale curve once a read establishes none.
#[sqlx::test]
async fn the_fee_scheduler_curve_round_trips_and_can_be_cleared(pool: PgPool) {
    let repo = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;

    // `28BDU1…`'s real curve: 5000 bps decaying to 400 over 144 × 600 s.
    let scheduler = FeeSchedulerParams {
        cliff_fee_numerator: 500_000_000,
        number_of_period: 144,
        period_frequency: 600,
        reduction_factor: 3_194_444,
        activation_point: 1_785_180_416,
        activation_type: 1,
        kind: BaseFeeKind::SchedulerLinear,
    };
    let with_curve = PoolAccountProperties::MeteoraDammV2(MeteoraDammV2PoolAccountProperties {
        protocol_fee_percent: 20,
        referral_fee_percent: 20,
        base_fee_kind: Some(BaseFeeKind::SchedulerLinear),
        has_dynamic_fee: true,
        fee_scheduler: Some(scheduler),
        sqrt_min_price: None,
        sqrt_max_price: None,
        sqrt_price: None,
        collect_fee_mode: None,
        permanent_lock_liquidity: None,
        pool_activation_type: None,
    });

    assert_eq!(
        repo.set_pool_account(&pk(1), &with_curve).await.unwrap(),
        None,
        "a curve that fits drops nothing"
    );

    let row = sqlx::query!(
        r#"SELECT cliff_fee_numerator, number_of_period, period_frequency,
                  reduction_factor, activation_point, activation_type
           FROM meteora_damm_v2_pool_properties WHERE pool_address = $1"#,
        pk(1).to_string()
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(row.cliff_fee_numerator, Some(500_000_000));
    assert_eq!(row.number_of_period, Some(144));
    assert_eq!(row.period_frequency, Some(600));
    assert_eq!(row.reduction_factor, Some(3_194_444));
    assert_eq!(row.activation_point, Some(1_785_180_416));
    assert_eq!(row.activation_type, Some(1));

    // Now a read that establishes no curve — a constant pool, or an account too
    // short for the scheduler offsets. The six must go back to NULL.
    repo.set_pool_account(&pk(1), &properties_only(Some(BaseFeeKind::Constant)))
        .await
        .unwrap();

    let cleared = sqlx::query!(
        r#"SELECT cliff_fee_numerator, period_frequency, activation_type
           FROM meteora_damm_v2_pool_properties WHERE pool_address = $1"#,
        pk(1).to_string()
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(
        cleared.cliff_fee_numerator, None,
        "a curve must not outlive the shape it belonged to"
    );
    assert_eq!(cleared.period_frequency, None);
    assert_eq!(cleared.activation_type, None);
}

/// Mutation: `?` on the curve's conversion, which would sink the whole write and keep
/// the pool queued forever.
#[sqlx::test]
async fn an_out_of_range_curve_costs_the_curve_and_nothing_else(pool: PgPool) {
    let repo = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;

    let props = PoolAccountProperties::MeteoraDammV2(MeteoraDammV2PoolAccountProperties {
        protocol_fee_percent: 20,
        referral_fee_percent: 20,
        base_fee_kind: Some(BaseFeeKind::SchedulerLinear),
        has_dynamic_fee: true,
        fee_scheduler: Some(FeeSchedulerParams {
            cliff_fee_numerator: 500_000_000,
            number_of_period: 144,
            // Past i64::MAX — no BIGINT holds it.
            period_frequency: u64::MAX,
            reduction_factor: 3_194_444,
            activation_point: 1_785_180_416,
            activation_type: 1,
            kind: BaseFeeKind::SchedulerLinear,
        }),
        sqrt_min_price: None,
        sqrt_max_price: None,
        sqrt_price: None,
        collect_fee_mode: None,
        permanent_lock_liquidity: None,
        pool_activation_type: None,
    });

    let dropped = repo
        .set_pool_account(&pk(1), &props)
        .await
        .expect("an unstorable curve must not fail the write");

    assert_eq!(
        dropped,
        Some(FieldOutOfRange {
            field: "period_frequency"
        }),
        "the caller is told which field cost the curve"
    );

    let stored = read_properties(&pool, &pk(1))
        .await
        .expect("the satellite row must exist");
    assert_eq!(stored.protocol_fee_percent, Some(20));
    assert_eq!(stored.base_fee_kind.as_deref(), Some("scheduler_linear"));
    assert_eq!(stored.has_dynamic_fee, Some(true));
    assert_eq!(
        stored.curve_columns, 0,
        "the curve is what is lost, and all that is lost"
    );
}

/// The repository rebuilds the curve from what the store holds, and says why when it cannot.
/// Mutation: a corrupt row read back as a curve, or as an absence without a reason.
#[sqlx::test]
async fn a_corrupt_stored_curve_is_read_back_with_its_reason(pool: PgPool) {
    let repo = PgMeteoraDammV2PoolPropertiesRepository::new(pool.clone());
    seed_pool(&pool, pk(1), Protocol::MeteoraDammV2, 1).await;
    let with_curve = PoolAccountProperties::MeteoraDammV2(MeteoraDammV2PoolAccountProperties {
        base_fee_kind: Some(BaseFeeKind::SchedulerLinear),
        fee_scheduler: Some(FeeSchedulerParams {
            cliff_fee_numerator: 500_000_000,
            number_of_period: 144,
            period_frequency: 600,
            reduction_factor: 3_194_444,
            activation_point: 1_785_180_416,
            activation_type: 1,
            kind: BaseFeeKind::SchedulerLinear,
        }),
        ..damm_v2_half(properties_only(None))
    });
    repo.set_pool_account(&pk(1), &with_curve).await.unwrap();
    let corrupt = |period_frequency: Option<i64>| {
        sqlx::query(
            "UPDATE meteora_damm_v2_pool_properties SET period_frequency = $2
              WHERE pool_address = $1",
        )
        .bind(pk(1).to_string())
        .bind(period_frequency)
        .execute(&pool)
    };

    let whole = repo.find_by_pool(&pk(1)).await.unwrap().expect("row");
    assert!(whole.fee_scheduler.is_some());
    assert_eq!(whole.fee_scheduler_dropped, None);

    corrupt(Some(-1)).await.expect("corrupting the row failed");
    let negative = repo.find_by_pool(&pk(1)).await.unwrap().expect("row");
    assert_eq!(negative.fee_scheduler, None);
    assert_eq!(
        negative.fee_scheduler_dropped,
        Some(FeeSchedulerDrop::OutOfRange(FieldOutOfRange {
            field: "period_frequency"
        }))
    );

    corrupt(None).await.expect("corrupting the row failed");
    let partial = repo.find_by_pool(&pk(1)).await.unwrap().expect("row");
    assert_eq!(partial.fee_scheduler, None);
    assert_eq!(
        partial.fee_scheduler_dropped,
        Some(FeeSchedulerDrop::PartlyNull)
    );
}

/// The cp-amm half of a payload built by [`properties_only`].
fn damm_v2_half(properties: PoolAccountProperties) -> MeteoraDammV2PoolAccountProperties {
    match properties {
        PoolAccountProperties::MeteoraDammV2(props) => props,
        other => panic!("expected cp-amm properties, got {other:?}"),
    }
}

/// Mutation: a condition of either `NOT EXISTS` dropped, or the registry condition dropped.
#[sqlx::test(migrations = false)]
async fn the_migration_flags_the_pools_only_their_satellite_kept_queued(pool: PgPool) {
    let migrator = sqlx::migrate!("./migrations");
    migrator.run_to(60, &pool).await.unwrap();

    let pools = [
        (pk(1), Protocol::MeteoraDammV2, true),
        (pk(2), Protocol::MeteoraDammV2, true),
        (pk(3), Protocol::MeteoraDammV2, true),
        (pk(4), Protocol::MeteoraDlmm, true),
        (pk(5), Protocol::MeteoraDlmm, true),
        (pk(6), Protocol::MeteoraDammV2, false),
    ];
    for (seq, (addr, protocol, registry_filled)) in pools.iter().enumerate() {
        seed_pool(&pool, *addr, *protocol, seq as i64 + 1).await;
        if *registry_filled {
            sqlx::query(
                "UPDATE pools SET token_a_mint = $2, token_b_mint = $3, fee_bps = 25
                 WHERE pool_address = $1",
            )
            .bind(addr.to_string())
            .bind(pk(10).to_string())
            .bind(pk(11).to_string())
            .execute(&pool)
            .await
            .unwrap();
        }
    }
    // pk(1) has no satellite; pk(2) lacks `has_dynamic_fee`; pk(3) is complete.
    sqlx::query(
        "INSERT INTO meteora_damm_v2_pool_properties
             (pool_address, protocol_fee_percent, referral_fee_percent, has_dynamic_fee)
         VALUES ($1, 20, 20, NULL), ($2, 20, 20, false)",
    )
    .bind(pk(2).to_string())
    .bind(pk(3).to_string())
    .execute(&pool)
    .await
    .unwrap();
    // pk(4) has no satellite; pk(5) lacks `bin_step`.
    sqlx::query(
        "INSERT INTO meteora_dlmm_pool_properties (pool_address, bin_step) VALUES ($1, NULL)",
    )
    .bind(pk(5).to_string())
    .execute(&pool)
    .await
    .unwrap();

    migrator.run(&pool).await.unwrap();

    let flagged: Vec<String> = sqlx::query_scalar(
        "SELECT pool_address FROM pools WHERE needs_refresh ORDER BY first_seen_at",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        flagged,
        [pk(1), pk(2), pk(4), pk(5)].map(|p| p.to_string()).to_vec(),
        "only a pool with its registry filled and its satellite missing or incomplete is flagged"
    );
}
