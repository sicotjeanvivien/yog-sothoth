//! Postgres implementation of [`AnalyticRepository`]: one transaction per cycle, whose only
//! per-protocol parts are each protocol's tranches, liquidity, rotation runs and births, one per
//! TVL measure, and one per locked reading.
//!
//! [`AnalyticRepository`]: yog_core::domain::AnalyticRepository

mod meteora_damm_v2;

use crate::repositories::helper::{interval_of, map_sqlx_error};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgExecutor, PgPool, Postgres, Transaction, postgres::types::PgInterval};
use yog_core::{
    RepositoryResult,
    domain::{
        AnalyticProgress, AnalyticRepository, CycleOutcome, CycleWrite, LockedReading, Protocol,
        TRANCHE, TvlMeasure, Window,
    },
};

#[derive(Clone)]
pub struct PgAnalyticRepository {
    pool: PgPool,
}

impl PgAnalyticRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AnalyticRepository for PgAnalyticRepository {
    async fn progress(&self) -> RepositoryResult<AnalyticProgress> {
        progress(&self.pool).await
    }

    async fn write_cycle(&self, cycle: &CycleWrite) -> RepositoryResult<CycleOutcome> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx_error)?;
        lock_out_other_writers(&mut tx).await?;
        let cycle = cycle.without_written(progress(&mut *tx).await?);

        let mut tranches_written = 0;
        let mut tranche = cycle.tranches_from;
        // ⚠️ One statement per tranche: a whole catch-up in one would outlast its timeout.
        while tranche <= cycle.tranches_through {
            meteora_damm_v2::value_tranche(&mut tx, tranche, tranche_interval()).await?;
            meteora_damm_v2::value_liquidity_tranche(&mut tx, tranche, tranche_interval()).await?;
            meteora_damm_v2::value_first_deposits_tranche(&mut tx, tranche, tranche_interval())
                .await?;
            meteora_damm_v2::value_claims_tranche(&mut tx, tranche, tranche_interval()).await?;
            tranches_written += 1;
            tranche += TRANCHE;
        }
        record_tranches(
            &mut tx,
            cycle.tranches_from,
            cycle.tranches_through,
            cycle.at,
        )
        .await?;
        // ⚠️ Without a tranche written, `tranches_through` may lie before the last one written.
        if tranches_written > 0 {
            meteora_damm_v2::write_rotation_runs(
                &mut tx,
                cycle.tranches_from,
                cycle.tranches_through,
                tranche_interval(),
            )
            .await?;
        }
        let pool_hours = upsert_pool_hourly(&mut tx, cycle.from, cycle.through).await?;
        upsert_protocol_hourly(&mut tx, cycle.from, cycle.through).await?;
        meteora_damm_v2::upsert_liquidity_hourly(
            &mut tx,
            cycle.from,
            cycle.through,
            cycle.tranches_from,
        )
        .await?;
        meteora_damm_v2::upsert_births(&mut tx, cycle.from, cycle.through).await?;
        meteora_damm_v2::upsert_position_changes(&mut tx, cycle.from, cycle.through).await?;
        record_hours(&mut tx, cycle.from, cycle.through).await?;
        let hours_frozen = match cycle.freeze_through {
            Some(through) => {
                let frozen = freeze(&mut tx, cycle.from, through, cycle.at).await?;
                write_protocol_periods(&mut tx, cycle.from, through).await?;
                meteora_damm_v2::insert_pool_births(&mut tx, cycle.from, through).await?;
                frozen
            }
            None => 0,
        };
        refresh_token_pool_ceilings(&mut tx, cycle.at).await?;
        if let Some(through) = cycle.freeze_through {
            replace_token_periods(&mut tx, through).await?;
        }

        tx.commit().await.map_err(map_sqlx_error)?;
        Ok(CycleOutcome {
            written: cycle,
            tranches_written,
            pool_hours,
            hours_frozen,
        })
    }

    async fn measure_tvl(
        &self,
        hour: DateTime<Utc>,
        at: DateTime<Utc>,
    ) -> RepositoryResult<TvlMeasure> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx_error)?;
        if measure_tvl(&mut tx, hour, at).await? == 0 {
            return Ok(TvlMeasure::AlreadyMeasured);
        }
        meteora_damm_v2::measure_discovered_tvl(&mut tx, hour).await?;
        tx.commit().await.map_err(map_sqlx_error)?;
        Ok(TvlMeasure::Measured)
    }

    async fn write_locked_reading(&self, hour: DateTime<Utc>) -> RepositoryResult<LockedReading> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx_error)?;
        let reading = meteora_damm_v2::write_locked_reading(
            &mut tx,
            hour,
            interval_of(Window::Month.duration()),
        )
        .await?;
        tx.commit().await.map_err(map_sqlx_error)?;
        Ok(reading)
    }
}

/// ⚠️ Before the progress is read: a concurrent cycle is then either committed
/// and seen, or not begun. Readers are not blocked.
async fn lock_out_other_writers(tx: &mut Transaction<'static, Postgres>) -> RepositoryResult<()> {
    sqlx::query!("LOCK TABLE analytic_hours IN EXCLUSIVE MODE")
        .execute(&mut **tx)
        .await
        .map_err(map_sqlx_error)?;
    Ok(())
}

/// [`TRANCHE`] as Postgres takes it.
fn tranche_interval() -> PgInterval {
    interval_of(TRANCHE)
}

/// Read again inside the cycle's transaction: what a cycle committed since
/// this one was planned must stay out of it.
async fn progress<'e>(executor: impl PgExecutor<'e>) -> RepositoryResult<AnalyticProgress> {
    let row = sqlx::query!(
        r#"
        SELECT (SELECT MIN(bucket) FROM analytic_hours) AS "first_hour?: DateTime<Utc>",
               (SELECT MAX(bucket) FROM analytic_hours WHERE frozen_at IS NOT NULL)
                   AS "last_frozen?: DateTime<Utc>",
               (SELECT MAX(bucket) FROM analytic_tranches) AS "last_tranche?: DateTime<Utc>"
        "#
    )
    .fetch_one(executor)
    .await
    .map_err(map_sqlx_error)?;

    Ok(AnalyticProgress {
        first_hour: row.first_hour,
        last_frozen: row.last_frozen,
        last_tranche: row.last_tranche,
    })
}

/// ⚠️ A plain insert: a tranche written twice is a bug, and fails the cycle.
async fn record_tranches(
    tx: &mut Transaction<'static, Postgres>,
    from: DateTime<Utc>,
    through: DateTime<Utc>,
    at: DateTime<Utc>,
) -> RepositoryResult<()> {
    sqlx::query!(
        r#"
        INSERT INTO analytic_tranches (bucket, written_at, rotations, claims, first_deposits)
        SELECT generate_series($1::TIMESTAMPTZ, $2::TIMESTAMPTZ, $4::INTERVAL), $3, true, true, true
        "#,
        from,
        through,
        at,
        tranche_interval(),
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// Every protocol's valued tranches of the hours, summed per pool and hour.
/// Returns the facts upserted.
async fn upsert_pool_hourly(
    tx: &mut Transaction<'static, Postgres>,
    from: DateTime<Utc>,
    through: DateTime<Utc>,
) -> RepositoryResult<u64> {
    let upserted = sqlx::query!(
        r#"
        INSERT INTO analytic_pool_hourly (
            pool_address, bucket, protocol, swap_count, valued,
            volume_in_a_usd, volume_in_b_usd, fees_usd, lp_fees_usd,
            protocol_fees_usd, referral_fees_usd, claiming_fees_usd, compounding_fees_usd
        )
        SELECT pool_address, time_bucket('1 hour', bucket), protocol,
               SUM(swap_count), bool_and(valued),
               CASE WHEN bool_and(valued) THEN SUM(volume_in_a_usd) END,
               CASE WHEN bool_and(valued) THEN SUM(volume_in_b_usd) END,
               CASE WHEN bool_and(valued) THEN SUM(fees_usd) END,
               CASE WHEN bool_and(valued) THEN SUM(lp_fees_usd) END,
               CASE WHEN bool_and(valued) THEN SUM(protocol_fees_usd) END,
               CASE WHEN bool_and(valued) THEN SUM(referral_fees_usd) END,
               -- ⚠️ The split by COUNT, not by SUM alone, which skips a tranche written before it.
               CASE WHEN bool_and(valued) AND COUNT(claiming_fees_usd) = COUNT(*)
                    THEN SUM(claiming_fees_usd) END,
               CASE WHEN bool_and(valued) AND COUNT(compounding_fees_usd) = COUNT(*)
                    THEN SUM(compounding_fees_usd) END
          FROM analytic_pool_5min
         WHERE bucket >= $1 AND bucket < $2::TIMESTAMPTZ + INTERVAL '1 hour'
         GROUP BY pool_address, time_bucket('1 hour', bucket), protocol
        ON CONFLICT (pool_address, bucket) DO UPDATE SET
            protocol          = EXCLUDED.protocol,
            swap_count        = EXCLUDED.swap_count,
            valued            = EXCLUDED.valued,
            volume_in_a_usd   = EXCLUDED.volume_in_a_usd,
            volume_in_b_usd   = EXCLUDED.volume_in_b_usd,
            fees_usd          = EXCLUDED.fees_usd,
            lp_fees_usd       = EXCLUDED.lp_fees_usd,
            protocol_fees_usd = EXCLUDED.protocol_fees_usd,
            referral_fees_usd = EXCLUDED.referral_fees_usd,
            claiming_fees_usd    = EXCLUDED.claiming_fees_usd,
            compounding_fees_usd = EXCLUDED.compounding_fees_usd
        "#,
        from,
        through,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(upserted.rows_affected())
}

/// The protocols whose tranches the cycle values: the only ones whose hours count 0 without a fact.
pub(crate) const MEASURED: [Protocol; 1] = [Protocol::MeteoraDammV2];

/// The facts of the hours summed per measured protocol, an hour without any at 0.
async fn upsert_protocol_hourly(
    tx: &mut Transaction<'static, Postgres>,
    from: DateTime<Utc>,
    through: DateTime<Utc>,
) -> RepositoryResult<()> {
    let measured: Vec<&str> = MEASURED.iter().map(|p| p.as_str()).collect();
    sqlx::query!(
        r#"
        INSERT INTO analytic_protocol_hourly (
            protocol, bucket, volume_usd, fees_usd, lp_fees_usd,
            protocol_fees_usd, referral_fees_usd, claiming_fees_usd, compounding_fees_usd,
            swap_count, active_pools, active_pools_valued
        )
        -- ⚠️ 0 only for an hour without any pool: one whose pools are all unvalued sums to NULL.
        SELECT pr.protocol, h.bucket,
               CASE WHEN a.bucket IS NULL THEN 0 ELSE a.volume_usd END,
               CASE WHEN a.bucket IS NULL THEN 0 ELSE a.fees_usd END,
               CASE WHEN a.bucket IS NULL THEN 0 ELSE a.lp_fees_usd END,
               CASE WHEN a.bucket IS NULL THEN 0 ELSE a.protocol_fees_usd END,
               CASE WHEN a.bucket IS NULL THEN 0 ELSE a.referral_fees_usd END,
               CASE WHEN a.bucket IS NULL THEN 0 ELSE a.claiming_fees_usd END,
               CASE WHEN a.bucket IS NULL THEN 0 ELSE a.compounding_fees_usd END,
               COALESCE(a.swap_count, 0), COALESCE(a.active_pools, 0),
               COALESCE(a.active_pools_valued, 0)
          FROM generate_series($1::TIMESTAMPTZ, $2::TIMESTAMPTZ, INTERVAL '1 hour') AS h (bucket)
         CROSS JOIN UNNEST($3::TEXT[]) AS pr (protocol)
          LEFT JOIN (
              SELECT protocol, bucket,
                     SUM(volume_in_a_usd + volume_in_b_usd) AS volume_usd,
                     SUM(fees_usd) AS fees_usd, SUM(lp_fees_usd) AS lp_fees_usd,
                     SUM(protocol_fees_usd) AS protocol_fees_usd,
                     SUM(referral_fees_usd) AS referral_fees_usd,
                     -- ⚠️ Unknown as soon as a pool's LP fees lack it: SUM alone would skip it.
                     CASE WHEN bool_and(claiming_fees_usd IS NOT NULL OR lp_fees_usd IS NULL)
                          THEN SUM(claiming_fees_usd) END AS claiming_fees_usd,
                     CASE WHEN bool_and(compounding_fees_usd IS NOT NULL OR lp_fees_usd IS NULL)
                          THEN SUM(compounding_fees_usd) END AS compounding_fees_usd,
                     SUM(swap_count) AS swap_count, COUNT(*) AS active_pools,
                     COUNT(*) FILTER (WHERE valued) AS active_pools_valued
                FROM analytic_pool_hourly
               WHERE bucket BETWEEN $1 AND $2
               GROUP BY protocol, bucket
          ) a ON a.protocol = pr.protocol AND a.bucket = h.bucket
        ON CONFLICT (protocol, bucket) DO UPDATE SET
            volume_usd          = EXCLUDED.volume_usd,
            fees_usd            = EXCLUDED.fees_usd,
            lp_fees_usd         = EXCLUDED.lp_fees_usd,
            protocol_fees_usd   = EXCLUDED.protocol_fees_usd,
            referral_fees_usd   = EXCLUDED.referral_fees_usd,
            claiming_fees_usd   = EXCLUDED.claiming_fees_usd,
            compounding_fees_usd = EXCLUDED.compounding_fees_usd,
            swap_count          = EXCLUDED.swap_count,
            active_pools        = EXCLUDED.active_pools,
            active_pools_valued = EXCLUDED.active_pools_valued
        "#,
        from,
        through,
        &measured as &[&str],
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

async fn record_hours(
    tx: &mut Transaction<'static, Postgres>,
    from: DateTime<Utc>,
    through: DateTime<Utc>,
) -> RepositoryResult<()> {
    sqlx::query!(
        r#"
        INSERT INTO analytic_hours (bucket)
        SELECT generate_series($1::TIMESTAMPTZ, $2::TIMESTAMPTZ, INTERVAL '1 hour')
        ON CONFLICT (bucket) DO NOTHING
        "#,
        from,
        through,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

async fn freeze(
    tx: &mut Transaction<'static, Postgres>,
    from: DateTime<Utc>,
    through: DateTime<Utc>,
    at: DateTime<Utc>,
) -> RepositoryResult<u64> {
    let frozen = sqlx::query!(
        r#"
        UPDATE analytic_hours
           SET frozen_at = $3
         WHERE bucket BETWEEN $1 AND $2
           AND frozen_at IS NULL
        "#,
        from,
        through,
        at,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(frozen.rows_affected())
}

/// [`Window::ALL`] as the two arrays the period queries unnest.
fn windows() -> (Vec<String>, Vec<i32>) {
    Window::ALL
        .iter()
        .map(|window| (window.as_str().to_owned(), window.hours()))
        .unzip()
}

/// The distinct pools of every protocol and window ending at each hour `from..=through` frozen;
/// a protocol without any gets 0, so a missing row means a window never counted.
async fn write_protocol_periods(
    tx: &mut Transaction<'static, Postgres>,
    from: DateTime<Utc>,
    through: DateTime<Utc>,
) -> RepositoryResult<()> {
    let (periods, hours) = windows();
    let protocols: Vec<&str> = Protocol::all().iter().map(|p| p.as_str()).collect();
    sqlx::query!(
        r#"
        -- ⚠️ Grouped per pool, then counted: a COUNT(DISTINCT) sorts, and spills.
        WITH frozen AS (
            SELECT generate_series($1::TIMESTAMPTZ, $2::TIMESTAMPTZ, INTERVAL '1 hour')
                       AS last_hour
        ),
        by_pool AS (
            SELECT h.last_hour, w.period, f.protocol, f.pool_address
              FROM frozen h
             CROSS JOIN UNNEST($3::TEXT[], $4::INT[]) AS w (period, hours)
              JOIN analytic_pool_hourly f
                ON f.bucket > h.last_hour - make_interval(hours => w.hours)
               AND f.bucket <= h.last_hour
             GROUP BY h.last_hour, w.period, f.protocol, f.pool_address
        )
        INSERT INTO analytic_protocol_periods (protocol, period, bucket, active_pools)
        SELECT pr.protocol, w.period, h.last_hour, COUNT(b.pool_address)
          FROM frozen h
         CROSS JOIN UNNEST($5::TEXT[]) AS pr (protocol)
         CROSS JOIN UNNEST($3::TEXT[]) AS w (period)
          LEFT JOIN by_pool b
                 ON b.last_hour = h.last_hour AND b.protocol = pr.protocol AND b.period = w.period
         GROUP BY h.last_hour, pr.protocol, w.period
        "#,
        from,
        through,
        &periods,
        &hours,
        &protocols as &[&str],
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// Every token of every window ending at `through`, in place of the last ones: the volume of
/// the pools that hold it, a swap counting for both sides (migration 054).
async fn replace_token_periods(
    tx: &mut Transaction<'static, Postgres>,
    through: DateTime<Utc>,
) -> RepositoryResult<()> {
    let (periods, hours) = windows();
    sqlx::query!(
        "SELECT yog_replace_token_periods($1, $2, $3)",
        through,
        &periods,
        &hours,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// Each token's highest price our pools' trades gave it within the witness window up to `at`,
/// which `token_stock_price` holds a market price against; a token out of the window is dropped.
async fn refresh_token_pool_ceilings(
    tx: &mut Transaction<'static, Postgres>,
    at: DateTime<Utc>,
) -> RepositoryResult<()> {
    sqlx::query!(
        r#"
        WITH witnessed AS (
            SELECT m.mint, max(m.price) AS ceiling_usd
              FROM analytic_pool_prices_5min q
              JOIN pools p ON p.pool_address = q.pool_address
             CROSS JOIN LATERAL (VALUES (p.token_a_mint::TEXT, q.pool_a_usd),
                                        (p.token_b_mint::TEXT, q.pool_b_usd)) m (mint, price)
             WHERE q.bucket >= $1::TIMESTAMPTZ - yog_pool_witness_window()
               AND m.mint IS NOT NULL AND m.price IS NOT NULL
             GROUP BY m.mint
        ),
        kept AS (
            INSERT INTO analytic_token_pool_ceilings (mint, ceiling_usd)
            SELECT mint, ceiling_usd FROM witnessed
            ON CONFLICT (mint) DO UPDATE SET ceiling_usd = EXCLUDED.ceiling_usd
             WHERE analytic_token_pool_ceilings.ceiling_usd <> EXCLUDED.ceiling_usd
        )
        DELETE FROM analytic_token_pool_ceilings c
         WHERE NOT EXISTS (SELECT 1 FROM witnessed w WHERE w.mint = c.mint)
        "#,
        at,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(())
}

/// The current TVL of every protocol, by the rule of `pool_current_tvl`, written to `hour`
/// unless it holds one already; the rows written.
async fn measure_tvl(
    tx: &mut Transaction<'static, Postgres>,
    hour: DateTime<Utc>,
    at: DateTime<Utc>,
) -> RepositoryResult<u64> {
    let written = sqlx::query!(
        r#"
        INSERT INTO analytic_protocol_tvl
            (protocol, bucket, tvl_usd, pools_priced, pools_unvalued, measured_at)
        SELECT p.protocol, $1, SUM(t.tvl_usd),
               COUNT(*) FILTER (WHERE t.tvl_usd IS NOT NULL),
               COUNT(*) FILTER (WHERE t.tvl_usd IS NULL), $2
          FROM pool_current_tvl t
          JOIN pools p ON p.pool_address = t.pool_address
         WHERE NOT EXISTS (SELECT 1 FROM analytic_protocol_tvl WHERE bucket = $1)
         GROUP BY p.protocol
        -- ⚠️ Reached only by a concurrent measure of the same hour.
        ON CONFLICT (protocol, bucket) DO UPDATE SET
            tvl_usd        = EXCLUDED.tvl_usd,
            pools_priced   = EXCLUDED.pools_priced,
            pools_unvalued = EXCLUDED.pools_unvalued,
            measured_at    = EXCLUDED.measured_at
        "#,
        hour,
        at,
    )
    .execute(&mut **tx)
    .await
    .map_err(map_sqlx_error)?;
    Ok(written.rows_affected())
}
