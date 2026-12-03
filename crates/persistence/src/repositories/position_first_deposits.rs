//! PostgreSQL implementation of [`PositionFirstDepositsLookup`]: the first deposits yog-analytic
//! wrote, by protocol over a period, whole or by bucket.

mod rows;

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use rows::{FirstDepositsBucketRow, FirstDepositsRow};
use sqlx::PgPool;
use yog_core::{
    RepositoryResult,
    domain::{
        FrozenPeriod, PositionFirstDeposits, PositionFirstDepositsLookup, Protocol, ProtocolBucket,
        TranchePeriod,
    },
};

use crate::repositories::helper::{SeriesBounds, interval_of, map_sqlx_error};

pub struct PgPositionFirstDepositsRepository {
    pool: PgPool,
}

impl PgPositionFirstDepositsRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PositionFirstDepositsLookup for PgPositionFirstDepositsRepository {
    async fn find_measured_since(
        &self,
        protocol: Protocol,
    ) -> RepositoryResult<Option<DateTime<Utc>>> {
        match protocol {
            // ⚠️ The tranche ledger is not per protocol: only DAMM v2's writer writes first deposits.
            Protocol::MeteoraDammV2 => {
                let row = sqlx::query!(
                    r#"
                    SELECT MIN(bucket) AS "since?: DateTime<Utc>"
                      FROM analytic_tranches
                     WHERE first_deposits
                    "#,
                )
                .fetch_one(&self.pool)
                .await
                .map_err(map_sqlx_error)?;
                Ok(row.since)
            }
            Protocol::MeteoraDlmm => Ok(None),
        }
    }

    async fn find_totals(
        &self,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<PositionFirstDeposits> {
        self.totals(period.from, period.as_of, protocol).await
    }

    async fn find_totals_in_tranches(
        &self,
        period: &TranchePeriod,
        protocol: Protocol,
    ) -> RepositoryResult<PositionFirstDeposits> {
        self.totals(period.from, period.as_of, protocol).await
    }

    async fn list_hourly(
        &self,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>> {
        self.list_series(SeriesBounds::frozen(period, TimeDelta::hours(1)), protocol)
            .await
    }

    async fn list_buckets(
        &self,
        period: &FrozenPeriod,
        width: TimeDelta,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>> {
        self.list_series(SeriesBounds::frozen(period, width), protocol)
            .await
    }

    async fn list_tranches(
        &self,
        period: &TranchePeriod,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>> {
        self.list_series(SeriesBounds::tranches(period), protocol)
            .await
    }
}

impl PgPositionFirstDepositsRepository {
    /// The first deposits in `from..as_of`.
    async fn totals(
        &self,
        from: DateTime<Utc>,
        as_of: DateTime<Utc>,
        protocol: Protocol,
    ) -> RepositoryResult<PositionFirstDeposits> {
        let row = sqlx::query_as!(
            FirstDepositsRow,
            r#"
            SELECT COUNT(*) AS "deposits!", COUNT(amount_usd) AS "deposits_valued!",
                   AVG(amount_usd) AS mean_usd,
                   -- ⚠️ `percentile_cont` answers in double precision: back to NUMERIC for the wire.
                   (percentile_cont(0.5) WITHIN GROUP (ORDER BY amount_usd))::NUMERIC AS median_usd
              FROM analytic_position_first_deposits
             WHERE protocol = $3 AND timestamp >= $1 AND timestamp < $2
            "#,
            from,
            as_of,
            protocol.as_str(),
        )
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        PositionFirstDeposits::try_from(row)
    }

    /// The first deposits by bucket of `bounds`, 0 in a bucket without; a bucket starting before
    /// the coverage is left out, never summed partial.
    async fn list_series(
        &self,
        bounds: SeriesBounds,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>> {
        let rows = sqlx::query_as!(
            FirstDepositsBucketRow,
            r#"
            SELECT $5::TEXT AS "protocol!", b.bucket AS "bucket_from!",
                   COALESCE(d.deposits, 0) AS "deposits!",
                   COALESCE(d.deposits_valued, 0) AS "deposits_valued!",
                   d.mean_usd, d.median_usd
              FROM generate_series($1::TIMESTAMPTZ, $2::TIMESTAMPTZ - $4::INTERVAL,
                                   $4::INTERVAL) AS b (bucket)
              -- ⚠️ Grouped, then joined: joined per bucket, the deposits are read once a bucket.
              LEFT JOIN (
                  SELECT time_bucket($4::INTERVAL, timestamp, $1::TIMESTAMPTZ) AS bucket,
                         COUNT(*) AS deposits, COUNT(amount_usd) AS deposits_valued,
                         AVG(amount_usd) AS mean_usd,
                         (percentile_cont(0.5) WITHIN GROUP (ORDER BY amount_usd))::NUMERIC
                             AS median_usd
                    FROM analytic_position_first_deposits
                   WHERE protocol = $5
                     AND timestamp >= GREATEST($1::TIMESTAMPTZ, $3::TIMESTAMPTZ)
                     AND timestamp < $2
                   GROUP BY 1
              ) d ON d.bucket = b.bucket
             WHERE b.bucket >= $3
             ORDER BY b.bucket
            "#,
            bounds.from,
            bounds.as_of,
            bounds.covered_since,
            interval_of(bounds.width),
            protocol.as_str(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        rows.into_iter().map(ProtocolBucket::try_from).collect()
    }
}
