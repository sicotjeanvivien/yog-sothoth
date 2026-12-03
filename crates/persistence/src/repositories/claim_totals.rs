//! PostgreSQL implementation of [`ClaimTotalsLookup`]: the claims yog-analytic valued, summed by
//! protocol over a period, whole or by bucket.

mod rows;

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use rows::{ClaimBucketRow, ClaimTotalsRow};
use sqlx::PgPool;
use yog_core::{
    RepositoryResult,
    domain::{
        ClaimKind, ClaimTotals, ClaimTotalsLookup, FrozenPeriod, Protocol, ProtocolBucket,
        TranchePeriod,
    },
};

use crate::repositories::helper::{SeriesBounds, interval_of, map_sqlx_error};

pub struct PgClaimTotalsRepository {
    pool: PgPool,
}

impl PgClaimTotalsRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ClaimTotalsLookup for PgClaimTotalsRepository {
    async fn find_measured_since(
        &self,
        protocol: Protocol,
    ) -> RepositoryResult<Option<DateTime<Utc>>> {
        match protocol {
            // ⚠️ The tranche ledger is not per protocol: only DAMM v2's writer values claims.
            Protocol::MeteoraDammV2 => {
                let row = sqlx::query!(
                    r#"
                    SELECT MIN(bucket) AS "since?: DateTime<Utc>"
                      FROM analytic_tranches
                     WHERE claims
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

    async fn find_position_fee_claim_totals(
        &self,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<ClaimTotals> {
        self.totals(ClaimKind::PositionFee, period.from, period.as_of, protocol)
            .await
    }

    async fn find_reward_claim_totals(
        &self,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<ClaimTotals> {
        self.totals(ClaimKind::Reward, period.from, period.as_of, protocol)
            .await
    }

    async fn find_totals_in_tranches(
        &self,
        kind: ClaimKind,
        period: &TranchePeriod,
        protocol: Protocol,
    ) -> RepositoryResult<ClaimTotals> {
        self.totals(kind, period.from, period.as_of, protocol).await
    }

    async fn list_hourly(
        &self,
        kind: ClaimKind,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<ClaimTotals>>> {
        self.list_series(
            kind,
            SeriesBounds::frozen(period, TimeDelta::hours(1)),
            protocol,
        )
        .await
    }

    async fn list_buckets(
        &self,
        kind: ClaimKind,
        period: &FrozenPeriod,
        width: TimeDelta,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<ClaimTotals>>> {
        self.list_series(kind, SeriesBounds::frozen(period, width), protocol)
            .await
    }

    async fn list_tranches(
        &self,
        kind: ClaimKind,
        period: &TranchePeriod,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<ClaimTotals>>> {
        self.list_series(kind, SeriesBounds::tranches(period), protocol)
            .await
    }
}

impl PgClaimTotalsRepository {
    /// `kind`'s claims in `from..as_of`, their owners distinct.
    async fn totals(
        &self,
        kind: ClaimKind,
        from: DateTime<Utc>,
        as_of: DateTime<Utc>,
        protocol: Protocol,
    ) -> RepositoryResult<ClaimTotals> {
        let row = match kind {
            ClaimKind::PositionFee => {
                sqlx::query_as!(
                    ClaimTotalsRow,
                    r#"
                    SELECT COUNT(*) AS "claims!", COUNT(amount_usd) AS "claims_valued!",
                           COALESCE(SUM(amount_usd), 0) AS "amount_usd!",
                           COUNT(DISTINCT owner) AS "owners!"
                      FROM analytic_position_fee_claims
                     WHERE protocol = $3 AND timestamp >= $1 AND timestamp < $2
                    "#,
                    from,
                    as_of,
                    protocol.as_str(),
                )
                .fetch_one(&self.pool)
                .await
            }
            ClaimKind::Reward => {
                sqlx::query_as!(
                    ClaimTotalsRow,
                    r#"
                    SELECT COUNT(*) AS "claims!", COUNT(amount_usd) AS "claims_valued!",
                           COALESCE(SUM(amount_usd), 0) AS "amount_usd!",
                           COUNT(DISTINCT owner) AS "owners!"
                      FROM analytic_reward_claims
                     WHERE protocol = $3 AND timestamp >= $1 AND timestamp < $2
                    "#,
                    from,
                    as_of,
                    protocol.as_str(),
                )
                .fetch_one(&self.pool)
                .await
            }
        }
        .map_err(map_sqlx_error)?;

        ClaimTotals::try_from(row)
    }

    /// `kind`'s claims by bucket of `bounds`, 0 in a bucket without; a bucket starting before the
    /// coverage is left out, never summed partial.
    async fn list_series(
        &self,
        kind: ClaimKind,
        bounds: SeriesBounds,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<ClaimTotals>>> {
        let rows = match kind {
            ClaimKind::PositionFee => {
                sqlx::query_as!(
                    ClaimBucketRow,
                    r#"
                    SELECT $5::TEXT AS "protocol!", b.bucket AS "bucket_from!",
                           COALESCE(c.claims, 0) AS "claims!",
                           COALESCE(c.claims_valued, 0) AS "claims_valued!",
                           COALESCE(c.amount_usd, 0) AS "amount_usd!",
                           COALESCE(c.owners, 0) AS "owners!"
                      FROM generate_series($1::TIMESTAMPTZ, $2::TIMESTAMPTZ - $4::INTERVAL,
                                           $4::INTERVAL) AS b (bucket)
                      -- ⚠️ Grouped, then joined: joined per bucket, the claims are read once a bucket.
                      LEFT JOIN (
                          SELECT time_bucket($4::INTERVAL, timestamp, $1::TIMESTAMPTZ) AS bucket,
                                 COUNT(*) AS claims, COUNT(amount_usd) AS claims_valued,
                                 SUM(amount_usd) AS amount_usd, COUNT(DISTINCT owner) AS owners
                            FROM analytic_position_fee_claims
                           WHERE protocol = $5
                             AND timestamp >= GREATEST($1::TIMESTAMPTZ, $3::TIMESTAMPTZ)
                             AND timestamp < $2
                           GROUP BY 1
                      ) c ON c.bucket = b.bucket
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
            }
            ClaimKind::Reward => {
                sqlx::query_as!(
                    ClaimBucketRow,
                    r#"
                    SELECT $5::TEXT AS "protocol!", b.bucket AS "bucket_from!",
                           COALESCE(c.claims, 0) AS "claims!",
                           COALESCE(c.claims_valued, 0) AS "claims_valued!",
                           COALESCE(c.amount_usd, 0) AS "amount_usd!",
                           COALESCE(c.owners, 0) AS "owners!"
                      FROM generate_series($1::TIMESTAMPTZ, $2::TIMESTAMPTZ - $4::INTERVAL,
                                           $4::INTERVAL) AS b (bucket)
                      LEFT JOIN (
                          SELECT time_bucket($4::INTERVAL, timestamp, $1::TIMESTAMPTZ) AS bucket,
                                 COUNT(*) AS claims, COUNT(amount_usd) AS claims_valued,
                                 SUM(amount_usd) AS amount_usd, COUNT(DISTINCT owner) AS owners
                            FROM analytic_reward_claims
                           WHERE protocol = $5
                             AND timestamp >= GREATEST($1::TIMESTAMPTZ, $3::TIMESTAMPTZ)
                             AND timestamp < $2
                           GROUP BY 1
                      ) c ON c.bucket = b.bucket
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
            }
        }
        .map_err(map_sqlx_error)?;

        rows.into_iter().map(ProtocolBucket::try_from).collect()
    }
}
