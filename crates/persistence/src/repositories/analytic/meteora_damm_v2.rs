//! The DAMM v2 branch: one tranche of its swaps, its pools' prices written
//! and the swaps valued at them in a single statement, then its liquidity moves;
//! its pools born; the TVL of its pools discovered, seen first without their birth; and its liquidity
//! locked at the reading, with the vesting releases to come.

use chrono::{DateTime, Utc};
use sqlx::{Postgres, Transaction, postgres::types::PgInterval};
use yog_core::{
    RepositoryResult,
    domain::{LockedReading, Protocol, QUOTED_MINTS, RUN_GAP, RUN_ROTATION},
};

use super::{interval_of, windows};
use crate::repositories::helper::{convert_decimal_to_bigdecimal, map_sqlx_error};

pub(super) async fn value_tranche(
    tx: &mut Transaction<'static, Postgres>,
    tranche: DateTime<Utc>,
    width: PgInterval,
) -> RepositoryResult<()> {
    sqlx::query_file!(
        "src/repositories/analytic/meteora_damm_v2_tranche.sql",
        tranche,
        Protocol::MeteoraDammV2.as_str(),
        width,
        &QUOTED_MINTS.map(|mint| mint.to_string())[..],
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// The rotation runs as of the tranches written through `through`, `from` the first of this cycle:
/// those not yet settled rewritten, a settled one written once with its hours.
pub(super) async fn write_rotation_runs(
    tx: &mut Transaction<'static, Postgres>,
    from: DateTime<Utc>,
    through: DateTime<Utc>,
    width: PgInterval,
) -> RepositoryResult<()> {
    sqlx::query!(
        "DELETE FROM analytic_rotation_runs WHERE protocol = $1 AND NOT settled",
        Protocol::MeteoraDammV2.as_str(),
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    sqlx::query_file!(
        "src/repositories/analytic/meteora_damm_v2_rotation_runs.sql",
        Protocol::MeteoraDammV2.as_str(),
        from,
        through,
        convert_decimal_to_bigdecimal(RUN_ROTATION, "RUN_ROTATION")?,
        interval_of(RUN_GAP),
        width,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// The tranche's claims of fees and rewards, each valued once at its pool's price in it, a reward
/// outside the pool at its market price.
pub(super) async fn value_claims_tranche(
    tx: &mut Transaction<'static, Postgres>,
    tranche: DateTime<Utc>,
    width: PgInterval,
) -> RepositoryResult<()> {
    sqlx::query_file!(
        "src/repositories/analytic/meteora_damm_v2_claims_tranche.sql",
        tranche,
        Protocol::MeteoraDammV2.as_str(),
        width,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// The tranche's liquidity moves, each valued once at its pool's price in it.
pub(super) async fn value_liquidity_tranche(
    tx: &mut Transaction<'static, Postgres>,
    tranche: DateTime<Utc>,
    width: PgInterval,
) -> RepositoryResult<()> {
    sqlx::query_file!(
        "src/repositories/analytic/meteora_damm_v2_liquidity_tranche.sql",
        tranche,
        Protocol::MeteoraDammV2.as_str(),
        width,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// The tranche's first deposits: the first `add` of each position opened in a pool that already
/// existed, with the value its move was written with.
pub(super) async fn value_first_deposits_tranche(
    tx: &mut Transaction<'static, Postgres>,
    tranche: DateTime<Utc>,
    width: PgInterval,
) -> RepositoryResult<()> {
    sqlx::query_file!(
        "src/repositories/analytic/meteora_damm_v2_first_deposits_tranche.sql",
        tranche,
        Protocol::MeteoraDammV2.as_str(),
        width,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// The moves of the hours `from..=through` summed, each hour rewritten whole, zero included, but
/// none before the first hour whose tranches were all valued with their moves.
/// `next_tranche` is the first tranche this cycle values.
pub(super) async fn upsert_liquidity_hourly(
    tx: &mut Transaction<'static, Postgres>,
    from: DateTime<Utc>,
    through: DateTime<Utc>,
    next_tranche: DateTime<Utc>,
) -> RepositoryResult<()> {
    sqlx::query!(
        r#"
        INSERT INTO analytic_protocol_liquidity_hourly (
            protocol, bucket, created_usd, added_usd, removed_usd, moves, moves_valued
        )
        SELECT $3, h.bucket,
               COALESCE(SUM(m.amount_usd) FILTER (WHERE m.kind = 'create'), 0),
               COALESCE(SUM(m.amount_usd) FILTER (WHERE m.kind = 'add'), 0),
               COALESCE(SUM(m.amount_usd) FILTER (WHERE m.kind = 'remove'), 0),
               COUNT(m.signature), COUNT(m.amount_usd)
          FROM generate_series($1::TIMESTAMPTZ, $2::TIMESTAMPTZ, INTERVAL '1 hour') AS h (bucket)
          LEFT JOIN analytic_liquidity_moves m
                 ON m.protocol = $3
                AND m.timestamp >= h.bucket AND m.timestamp < h.bucket + INTERVAL '1 hour'
         -- ⚠️ Before the first hour written, an hour starting before `next_tranche` holds
         -- tranches valued without their moves: it would read as an hour without any.
         WHERE h.bucket >= COALESCE(
                   (SELECT MIN(bucket) FROM analytic_protocol_liquidity_hourly WHERE protocol = $3),
                   date_trunc('hour', $4::TIMESTAMPTZ - INTERVAL '1 microsecond') + INTERVAL '1 hour')
         GROUP BY h.bucket
        ON CONFLICT (protocol, bucket) DO UPDATE SET
            created_usd  = EXCLUDED.created_usd,
            added_usd    = EXCLUDED.added_usd,
            removed_usd  = EXCLUDED.removed_usd,
            moves        = EXCLUDED.moves,
            moves_valued = EXCLUDED.moves_valued
        "#,
        from,
        through,
        Protocol::MeteoraDammV2.as_str(),
        next_tranche,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// The pools initialized in the hours `from..=through`, each hour rewritten whole, zero included.
pub(super) async fn upsert_births(
    tx: &mut Transaction<'static, Postgres>,
    from: DateTime<Utc>,
    through: DateTime<Utc>,
) -> RepositoryResult<()> {
    sqlx::query!(
        r#"
        INSERT INTO analytic_protocol_births_hourly (protocol, bucket, births)
        SELECT $3, h.bucket, COUNT(DISTINCT e.pool_address)
          FROM generate_series($1::TIMESTAMPTZ, $2::TIMESTAMPTZ, INTERVAL '1 hour') AS h (bucket)
          LEFT JOIN meteora_damm_v2_initialize_pool_events e
                 ON e.timestamp >= h.bucket AND e.timestamp < h.bucket + INTERVAL '1 hour'
                -- ⚠️ Constant bounds too: the planner excludes chunks on them, never on `h.bucket`.
                AND e.timestamp >= $1 AND e.timestamp < $2::TIMESTAMPTZ + INTERVAL '1 hour'
         GROUP BY h.bucket
        ON CONFLICT (protocol, bucket) DO UPDATE SET births = EXCLUDED.births
        "#,
        from,
        through,
        Protocol::MeteoraDammV2.as_str(),
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// The pools born in the hours `from..=through`, frozen by this cycle, with their locks at birth.
/// ⚠️ A plain insert: an hour frozen twice is a bug, and fails the cycle.
pub(super) async fn insert_pool_births(
    tx: &mut Transaction<'static, Postgres>,
    from: DateTime<Utc>,
    through: DateTime<Utc>,
) -> RepositoryResult<()> {
    sqlx::query!(
        r#"
        INSERT INTO analytic_pool_births
            (pool_address, protocol, timestamp, creator, lock_kind, locked_share, vesting_seconds)
        SELECT b.pool_address, $3, b.timestamp, b.creator, b.lock_kind, b.locked_share,
               b.vesting_seconds
          FROM meteora_damm_v2_pool_births($1, $2) AS b
        "#,
        from,
        through,
        Protocol::MeteoraDammV2.as_str(),
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// The positions opened, locked, split and closed in the hours `from..=through`, each hour
/// rewritten whole, zero included; an hour missing since the last one written is written too.
pub(super) async fn upsert_position_changes(
    tx: &mut Transaction<'static, Postgres>,
    from: DateTime<Utc>,
    through: DateTime<Utc>,
) -> RepositoryResult<()> {
    sqlx::query!(
        r#"
        INSERT INTO analytic_protocol_position_changes_hourly
            (protocol, bucket, opened, vesting_locks, permanent_locks, splits, closed)
        SELECT $3, c.*
          FROM meteora_damm_v2_position_changes(
                   LEAST($1, (SELECT MAX(bucket) + INTERVAL '1 hour'
                                FROM analytic_protocol_position_changes_hourly
                               WHERE protocol = $3)),
                   $2) AS c
        ON CONFLICT (protocol, bucket) DO UPDATE SET
            opened          = EXCLUDED.opened,
            vesting_locks   = EXCLUDED.vesting_locks,
            permanent_locks = EXCLUDED.permanent_locks,
            splits          = EXCLUDED.splits,
            closed          = EXCLUDED.closed
        -- ⚠️ A frozen hour, before `from`, is written once: missing, never rewritten.
        WHERE analytic_protocol_position_changes_hourly.bucket >= $1
        "#,
        from,
        through,
        Protocol::MeteoraDammV2.as_str(),
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// The current TVL of the pools first seen in each window ending with `hour`, their birth
/// unobserved, counted among those `pool_current_tvl` holds: what a variation of the TVL would
/// take for a deposit. 0 for a window without.
pub(super) async fn measure_discovered_tvl(
    tx: &mut Transaction<'static, Postgres>,
    hour: DateTime<Utc>,
) -> RepositoryResult<()> {
    let (periods, hours) = windows();
    sqlx::query!(
        r#"
        INSERT INTO analytic_protocol_tvl_discovered (protocol, period, bucket, tvl_usd, pools)
        SELECT $2, w.period, $1, COALESCE(SUM(t.tvl_usd), 0), COUNT(t.pool_address)
          FROM UNNEST($3::TEXT[], $4::INT[]) AS w (period, hours)
          LEFT JOIN analytic_protocol_tvl s
                 ON s.protocol = $2 AND s.bucket = $1::TIMESTAMPTZ - make_interval(hours => w.hours)
          -- ⚠️ From the start point's last measure, not `from`: a pool first seen in between
          -- would be in neither TVL.
          LEFT JOIN pools p
                 ON p.protocol = $2
                AND p.first_seen_at >= COALESCE(s.measured_at,
                        $1::TIMESTAMPTZ + INTERVAL '1 hour' - make_interval(hours => w.hours))
                AND NOT EXISTS (SELECT 1 FROM meteora_damm_v2_initialize_pool_events b
                                 WHERE b.pool_address = p.pool_address)
          LEFT JOIN pool_current_tvl t ON t.pool_address = p.pool_address
         GROUP BY w.period
        ON CONFLICT (protocol, period, bucket) DO UPDATE SET
            tvl_usd = EXCLUDED.tvl_usd,
            pools   = EXCLUDED.pools
        "#,
        hour,
        Protocol::MeteoraDammV2.as_str(),
        &periods,
        &hours,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// The liquidity locked when `hour`'s TVL was measured, in its reading: the protocol's figures,
/// every protocol's tokens, and the vesting releases within `horizon`, the last two replacing the
/// last reading's. One statement, so the pools' locked liquidity is computed once.
pub(super) async fn write_locked_reading(
    tx: &mut Transaction<'static, Postgres>,
    hour: DateTime<Utc>,
    horizon: PgInterval,
) -> RepositoryResult<LockedReading> {
    // ⚠️ Two measures at once would each empty what the other has not written yet.
    sqlx::query!("LOCK TABLE analytic_tvl_by_token, analytic_vesting_unlocks IN EXCLUSIVE MODE")
        .execute(&mut **tx)
        .await
        .map_err(map_sqlx_error)?;
    // ⚠️ After the lock: a reading committed while this one waited is seen, and not written twice.
    let tvl = sqlx::query!(
        r#"SELECT measured_at, locked_usd IS NOT NULL AS "read!" FROM analytic_protocol_tvl
            WHERE protocol = $1 AND bucket = $2"#,
        Protocol::MeteoraDammV2.as_str(),
        hour,
    )
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    let at = match tvl {
        None => return Ok(LockedReading::WithoutTvl),
        Some(tvl) if tvl.read => return Ok(LockedReading::AlreadyWritten),
        // ⚠️ The TVL's instant, not now: the API reads the releases from it.
        Some(tvl) => tvl.measured_at,
    };
    sqlx::query!("DELETE FROM analytic_tvl_by_token")
        .execute(&mut **tx)
        .await
        .map_err(map_sqlx_error)?;
    sqlx::query!("DELETE FROM analytic_vesting_unlocks")
        .execute(&mut **tx)
        .await
        .map_err(map_sqlx_error)?;
    sqlx::query_file!(
        "src/repositories/analytic/meteora_damm_v2_locked_reading.sql",
        hour,
        at,
        Protocol::MeteoraDammV2.as_str(),
        horizon,
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(LockedReading::Written)
}
