//! PostgreSQL implementation of [`PositionFirstDepositsLookup`]: the first deposits yog-analytic
//! wrote, by protocol over a period, whole or by bucket.

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{PgPool, types::BigDecimal};
use yog_core::{
    RepositoryResult,
    domain::{
        FrozenPeriod, PositionFirstDeposits, PositionFirstDepositsLookup, Protocol, ProtocolBucket,
        TranchePeriod,
    },
};

use crate::repositories::helper::{convert_bigdecimal_to_decimal, interval_of, map_sqlx_error};

struct FirstDepositsRow {
    deposits: i64,
    deposits_valued: i64,
    mean_usd: Option<BigDecimal>,
    median_usd: Option<BigDecimal>,
}

impl TryFrom<FirstDepositsRow> for PositionFirstDeposits {
    type Error = yog_core::RepositoryError;

    fn try_from(row: FirstDepositsRow) -> Result<Self, Self::Error> {
        Ok(Self {
            deposits: row.deposits,
            deposits_valued: row.deposits_valued,
            // ⚠️ `AVG` answers at a scale of 16 or more: `5.0000000000000000` on the wire.
            mean_usd: row
                .mean_usd
                .map(|v| convert_bigdecimal_to_decimal(v, "mean_usd").map(|d| d.normalize()))
                .transpose()?,
            median_usd: row
                .median_usd
                .map(|v| convert_bigdecimal_to_decimal(v, "median_usd"))
                .transpose()?,
        })
    }
}

struct FirstDepositsBucketRow {
    bucket_from: DateTime<Utc>,
    deposits: i64,
    deposits_valued: i64,
    mean_usd: Option<BigDecimal>,
    median_usd: Option<BigDecimal>,
}

/// The bounds of a series: buckets of `width` from `from` to `as_of`, none before `covered_since`.
struct SeriesBounds {
    from: DateTime<Utc>,
    as_of: DateTime<Utc>,
    covered_since: DateTime<Utc>,
    width: TimeDelta,
}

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
        self.list_series(frozen_bounds(period, TimeDelta::hours(1)), protocol)
            .await
    }

    async fn list_buckets(
        &self,
        period: &FrozenPeriod,
        width: TimeDelta,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>> {
        self.list_series(frozen_bounds(period, width), protocol)
            .await
    }

    async fn list_tranches(
        &self,
        period: &TranchePeriod,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>> {
        let bounds = SeriesBounds {
            from: period.from,
            as_of: period.as_of,
            covered_since: period.covered_since,
            width: TimeDelta::minutes(5),
        };
        self.list_series(bounds, protocol).await
    }
}

fn frozen_bounds(period: &FrozenPeriod, width: TimeDelta) -> SeriesBounds {
    SeriesBounds {
        from: period.from,
        as_of: period.as_of,
        covered_since: period.covered_since,
        width,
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
            SELECT b.bucket AS "bucket_from!", COALESCE(d.deposits, 0) AS "deposits!",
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

        rows.into_iter()
            .map(|row| {
                Ok(ProtocolBucket {
                    protocol,
                    from: row.bucket_from,
                    value: PositionFirstDeposits::try_from(FirstDepositsRow {
                        deposits: row.deposits,
                        deposits_valued: row.deposits_valued,
                        mean_usd: row.mean_usd,
                        median_usd: row.median_usd,
                    })?,
                })
            })
            .collect()
    }
}
