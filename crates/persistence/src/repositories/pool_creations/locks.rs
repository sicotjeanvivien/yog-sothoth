//! The DAMM v2 row's locks at birth, added to the counts of pools created: per period, or per
//! bucket of a series.

use std::collections::HashMap;

use chrono::{DateTime, TimeDelta, Utc};
use yog_core::{
    RepositoryResult,
    domain::{
        MeteoraDammV2BirthLock, MeteoraDammV2PoolBirthLocks, PoolCreations, PoolCreationsPart,
        Protocol, ProtocolBucket, ProtocolPoolCreations,
    },
};

use super::PgPoolCreationsRepository;
use super::rows::BirthLocksRow;
use crate::repositories::helper::{interval_of, map_sqlx_error};

impl PgPoolCreationsRepository {
    /// `totals` with the DAMM v2 row's locks over `from..as_of`, read from the creations
    /// themselves when `from_events`.
    pub(super) async fn with_total_locks(
        &self,
        mut totals: Vec<ProtocolPoolCreations>,
        from: DateTime<Utc>,
        as_of: DateTime<Utc>,
        from_events: bool,
    ) -> RepositoryResult<Vec<ProtocolPoolCreations>> {
        let Some(row) = totals
            .iter_mut()
            .find(|row| row.protocol == Protocol::MeteoraDammV2)
        else {
            return Ok(totals);
        };
        let mut locks = self
            .birth_locks(from, as_of, as_of - from, from_events)
            .await?;
        row.protocol_part = Some(PoolCreationsPart::MeteoraDammV2(
            locks.remove(&from).unwrap_or_else(no_births),
        ));
        Ok(totals)
    }

    /// `buckets` with each DAMM v2 bucket's locks, `width` wide on the grid ending at `as_of`.
    pub(super) async fn with_bucket_locks(
        &self,
        mut buckets: Vec<ProtocolBucket<PoolCreations>>,
        from: DateTime<Utc>,
        as_of: DateTime<Utc>,
        width: TimeDelta,
        from_events: bool,
    ) -> RepositoryResult<Vec<ProtocolBucket<PoolCreations>>> {
        if !buckets
            .iter()
            .any(|bucket| bucket.protocol == Protocol::MeteoraDammV2)
        {
            return Ok(buckets);
        }
        let mut locks = self.birth_locks(from, as_of, width, from_events).await?;
        for bucket in buckets
            .iter_mut()
            .filter(|bucket| bucket.protocol == Protocol::MeteoraDammV2)
        {
            bucket.value.protocol_part = Some(PoolCreationsPart::MeteoraDammV2(
                locks.remove(&bucket.from).unwrap_or_else(no_births),
            ));
        }
        Ok(buckets)
    }

    /// The DAMM v2 pools born in `from..as_of`, by lock, per bucket of `width` on the grid ending
    /// at `as_of`, keyed by its start; a bucket without a birth is absent.
    async fn birth_locks(
        &self,
        from: DateTime<Utc>,
        as_of: DateTime<Utc>,
        width: TimeDelta,
        from_events: bool,
    ) -> RepositoryResult<HashMap<DateTime<Utc>, MeteoraDammV2PoolBirthLocks>> {
        let rows = sqlx::query_as!(
            BirthLocksRow,
            r#"
            SELECT time_bucket($3::INTERVAL, b.timestamp, $2::TIMESTAMPTZ) AS "bucket_from!",
                   COUNT(*) FILTER (WHERE b.lock_kind = 'none') AS "none_pools!",
                   COUNT(*) FILTER (WHERE b.lock_kind = 'vesting') AS "vesting_pools!",
                   -- ⚠️ `percentile_cont` answers in double precision: back to NUMERIC for the wire.
                   (percentile_cont(0.5) WITHIN GROUP (ORDER BY b.locked_share)
                       FILTER (WHERE b.lock_kind = 'vesting'))::NUMERIC AS vesting_share,
                   (percentile_cont(0.5) WITHIN GROUP (ORDER BY b.vesting_seconds)
                       FILTER (WHERE b.lock_kind = 'vesting'))::NUMERIC AS vesting_seconds,
                   COUNT(*) FILTER (WHERE b.lock_kind = 'permanent') AS "permanent_pools!",
                   (percentile_cont(0.5) WITHIN GROUP (ORDER BY b.locked_share)
                       FILTER (WHERE b.lock_kind = 'permanent'))::NUMERIC AS permanent_share,
                   COUNT(*) FILTER (WHERE b.lock_kind = 'both') AS "both_pools!",
                   (percentile_cont(0.5) WITHIN GROUP (ORDER BY b.locked_share)
                       FILTER (WHERE b.lock_kind = 'both'))::NUMERIC AS both_share,
                   (percentile_cont(0.5) WITHIN GROUP (ORDER BY b.vesting_seconds)
                       FILTER (WHERE b.lock_kind = 'both'))::NUMERIC AS both_seconds
              FROM (
                  SELECT w.timestamp, w.lock_kind, w.locked_share, w.vesting_seconds
                    FROM analytic_pool_births w
                   WHERE NOT $4 AND w.protocol = $5 AND w.timestamp >= $1 AND w.timestamp < $2
                  UNION ALL
                  -- ⚠️ The function reads the hours from `$1` through `$2`'s: `$2` bounds it.
                  SELECT e.timestamp, e.lock_kind, e.locked_share, e.vesting_seconds
                    FROM meteora_damm_v2_pool_births($1, $2) e
                   WHERE $4 AND e.timestamp < $2
              ) b
             GROUP BY 1
            "#,
            from,
            as_of,
            interval_of(width),
            from_events,
            Protocol::MeteoraDammV2.as_str(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        rows.into_iter()
            .map(|row| Ok((row.bucket_from, row.into_locks()?)))
            .collect()
    }
}

/// The locks of a bucket in which no DAMM v2 pool was born.
fn no_births() -> MeteoraDammV2PoolBirthLocks {
    let none = MeteoraDammV2BirthLock {
        pools: 0,
        median_locked_share: None,
        median_vesting_seconds: None,
    };
    MeteoraDammV2PoolBirthLocks {
        none,
        vesting: none,
        permanent: none,
        both: none,
    }
}
