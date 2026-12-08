//! PostgreSQL implementation of [`PoolCreationsLookup`]: the births yog-analytic counted, by
//! protocol and hour, and the DAMM v2 pools it wrote with their locks at birth.

mod rows;

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use rows::{BirthLocksRow, CreatorBirthsRow, PoolCreationsRow};
use sqlx::PgPool;
use yog_core::{
    Cursor, Page, RepositoryResult,
    domain::{
        CreatorBirths, CreatorBirthsCursor, FrozenPeriod, MeteoraDammV2BirthLock,
        MeteoraDammV2PoolBirthLocks, PoolCreations, PoolCreationsLookup, PoolCreationsPart,
        Protocol, ProtocolBucket, ProtocolPoolCreations, TranchePeriod, Window,
    },
};

use crate::repositories::helper::{
    PageBuilder, QueryMode, bind_protocol_filter, interval_of, map_sqlx_error,
};

pub struct PgPoolCreationsRepository {
    pool: PgPool,
}

impl PgPoolCreationsRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PoolCreationsLookup for PgPoolCreationsRepository {
    async fn list_totals(
        &self,
        period: &FrozenPeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolPoolCreations>> {
        let rows = sqlx::query_as!(
            PoolCreationsRow,
            r#"
            SELECT protocol AS "protocol!", NULL::TIMESTAMPTZ AS bucket_from,
                   SUM(births)::BIGINT AS "pools!"
              FROM analytic_protocol_births_hourly
             WHERE bucket >= $1 AND bucket < $2
               AND ($3::TEXT IS NULL OR protocol = $3)
             GROUP BY protocol
             ORDER BY protocol
            "#,
            period.from,
            period.as_of,
            bind_protocol_filter(protocol),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        let totals = rows
            .into_iter()
            .map(ProtocolPoolCreations::try_from)
            .collect::<RepositoryResult<Vec<_>>>()?;
        self.with_total_locks(totals, period.from, period.as_of, false)
            .await
    }

    async fn list_hourly(
        &self,
        period: &FrozenPeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<PoolCreations>>> {
        let rows = sqlx::query_as!(
            PoolCreationsRow,
            r#"
            SELECT protocol, bucket AS "bucket_from?", births::BIGINT AS "pools!"
              FROM analytic_protocol_births_hourly
             WHERE bucket >= GREATEST($1::TIMESTAMPTZ, $3::TIMESTAMPTZ) AND bucket < $2
               AND ($4::TEXT IS NULL OR protocol = $4)
             ORDER BY bucket, protocol
            "#,
            period.from,
            period.as_of,
            period.covered_since,
            bind_protocol_filter(protocol),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        let buckets = rows
            .into_iter()
            .map(ProtocolBucket::try_from)
            .collect::<RepositoryResult<Vec<_>>>()?;
        self.with_bucket_locks(
            buckets,
            period.from,
            period.as_of,
            TimeDelta::hours(1),
            false,
        )
        .await
    }

    async fn list_buckets(
        &self,
        period: &FrozenPeriod,
        width: TimeDelta,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<PoolCreations>>> {
        let rows = sqlx::query_as!(
            PoolCreationsRow,
            r#"
            SELECT protocol AS "protocol!", bucket_from AS "bucket_from?",
                   SUM(births)::BIGINT AS "pools!"
              FROM (
                  SELECT b.*,
                         time_bucket($5::INTERVAL, bucket, origin => $2::TIMESTAMPTZ)
                             AS bucket_from
                    FROM analytic_protocol_births_hourly b
                   WHERE bucket >= $1 AND bucket < $2
                     AND ($4::TEXT IS NULL OR protocol = $4)
              ) hours
             WHERE bucket_from >= $3
             GROUP BY protocol, bucket_from
             ORDER BY bucket_from, protocol
            "#,
            period.from,
            period.as_of,
            period.covered_since,
            bind_protocol_filter(protocol),
            interval_of(width),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        let buckets = rows
            .into_iter()
            .map(ProtocolBucket::try_from)
            .collect::<RepositoryResult<Vec<_>>>()?;
        self.with_bucket_locks(buckets, period.from, period.as_of, width, false)
            .await
    }

    async fn list_totals_in_tranches(
        &self,
        period: &TranchePeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolPoolCreations>> {
        // ⚠️ DAMM v2's creations are the only ones yet: another protocol would add its table here.
        let rows = sqlx::query_as!(
            PoolCreationsRow,
            r#"
            SELECT $3::TEXT AS "protocol!", NULL::TIMESTAMPTZ AS bucket_from,
                   COUNT(DISTINCT e.pool_address) AS "pools!"
              FROM meteora_damm_v2_initialize_pool_events e
             WHERE e.timestamp >= $1 AND e.timestamp < $2
            -- ⚠️ HAVING, not WHERE: an aggregate without GROUP BY keeps its row, 0, for another protocol.
            HAVING $4::TEXT IS NULL OR $4 = $3
            "#,
            period.from,
            period.as_of,
            Protocol::MeteoraDammV2.as_str(),
            bind_protocol_filter(protocol),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        let totals = rows
            .into_iter()
            .map(ProtocolPoolCreations::try_from)
            .collect::<RepositoryResult<Vec<_>>>()?;
        self.with_total_locks(totals, period.from, period.as_of, true)
            .await
    }

    async fn list_tranches(
        &self,
        period: &TranchePeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<PoolCreations>>> {
        let rows = sqlx::query_as!(
            PoolCreationsRow,
            r#"
            SELECT $4::TEXT AS "protocol!", t.bucket AS bucket_from,
                   COUNT(DISTINCT e.pool_address) AS "pools!"
              FROM generate_series(GREATEST($1::TIMESTAMPTZ, $3::TIMESTAMPTZ),
                                   $2::TIMESTAMPTZ - INTERVAL '5 minutes',
                                   INTERVAL '5 minutes') AS t (bucket)
              LEFT JOIN meteora_damm_v2_initialize_pool_events e
                     ON e.timestamp >= t.bucket AND e.timestamp < t.bucket + INTERVAL '5 minutes'
                    -- ⚠️ Constant bounds too: the planner excludes chunks on them, never on `t.bucket`.
                    AND e.timestamp >= $1 AND e.timestamp < $2
             WHERE $5::TEXT IS NULL OR $5 = $4
             GROUP BY t.bucket
             ORDER BY t.bucket
            "#,
            period.from,
            period.as_of,
            period.covered_since,
            Protocol::MeteoraDammV2.as_str(),
            bind_protocol_filter(protocol),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        let buckets = rows
            .into_iter()
            .map(ProtocolBucket::try_from)
            .collect::<RepositoryResult<Vec<_>>>()?;
        self.with_bucket_locks(
            buckets,
            period.from,
            period.as_of,
            TimeDelta::minutes(5),
            true,
        )
        .await
    }

    async fn list_by_creator(
        &self,
        protocol: Protocol,
        period: &FrozenPeriod,
        window: Window,
        cursor: Option<CreatorBirthsCursor>,
        limit: i64,
    ) -> RepositoryResult<Page<CreatorBirths>> {
        let had_cursor = cursor.is_some();
        let creators = self
            .creators(protocol, period.from, period.as_of, cursor, limit, false)
            .await?;
        let page = PageBuilder::new(creators, limit, QueryMode::Forward, had_cursor).finalize(
            |c: &CreatorBirths| {
                Cursor::CreatorBirths(Box::new(CreatorBirthsCursor {
                    protocol,
                    window,
                    as_of: period.as_of,
                    pools: c.pools,
                    creator: c.creator,
                }))
            },
        );
        // ⚠️ Forward only: a previous cursor would be read forward from the first item.
        Ok(Page {
            prev_cursor: None,
            ..page
        })
    }

    async fn list_by_creator_in_tranches(
        &self,
        protocol: Protocol,
        period: &TranchePeriod,
        window: Window,
        cursor: Option<CreatorBirthsCursor>,
        limit: i64,
    ) -> RepositoryResult<Page<CreatorBirths>> {
        let had_cursor = cursor.is_some();
        let creators = self
            .creators(protocol, period.from, period.as_of, cursor, limit, true)
            .await?;
        let page = PageBuilder::new(creators, limit, QueryMode::Forward, had_cursor).finalize(
            |c: &CreatorBirths| {
                Cursor::CreatorBirths(Box::new(CreatorBirthsCursor {
                    protocol,
                    window,
                    as_of: period.as_of,
                    pools: c.pools,
                    creator: c.creator,
                }))
            },
        );
        // ⚠️ Forward only: a previous cursor would be read forward from the first item.
        Ok(Page {
            prev_cursor: None,
            ..page
        })
    }
}

impl PgPoolCreationsRepository {
    /// `totals` with the DAMM v2 row's locks over `from..as_of`, read from the creations
    /// themselves when `from_events`.
    async fn with_total_locks(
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
    async fn with_bucket_locks(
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

    /// The protocol's creators in `from..as_of`, the most pools first, ties by address, after
    /// `cursor`; read from the creations themselves when `from_events`.
    async fn creators(
        &self,
        protocol: Protocol,
        from: DateTime<Utc>,
        as_of: DateTime<Utc>,
        cursor: Option<CreatorBirthsCursor>,
        limit: i64,
        from_events: bool,
    ) -> RepositoryResult<Vec<CreatorBirths>> {
        let rows = sqlx::query_as!(
            CreatorBirthsRow,
            r#"
            SELECT b.creator AS "creator!", COUNT(*) AS "pools!",
                   COUNT(*) FILTER (WHERE b.lock_kind = 'none') AS "none!",
                   COUNT(*) FILTER (WHERE b.lock_kind = 'vesting') AS "vesting!",
                   COUNT(*) FILTER (WHERE b.lock_kind = 'permanent') AS "permanent!",
                   COUNT(*) FILTER (WHERE b.lock_kind = 'both') AS "both!"
              FROM (
                  SELECT w.creator, w.lock_kind
                    FROM analytic_pool_births w
                   WHERE NOT $3 AND w.protocol = $4 AND w.timestamp >= $1 AND w.timestamp < $2
                  UNION ALL
                  -- ⚠️ The function reads the hours from `$1` through `$2`'s: `$2` bounds it.
                  SELECT e.creator, e.lock_kind
                    FROM meteora_damm_v2_pool_births($1, $2) e
                   WHERE $3 AND $4 = $8 AND e.timestamp < $2
              ) b
             GROUP BY b.creator
            HAVING $5::BIGINT IS NULL
                OR COUNT(*) < $5 OR (COUNT(*) = $5 AND b.creator > $6)
             ORDER BY COUNT(*) DESC, b.creator
             LIMIT $7
            "#,
            from,
            as_of,
            from_events,
            protocol.as_str(),
            cursor.map(|c| c.pools),
            cursor.map(|c| c.creator.to_string()),
            limit + 1,
            Protocol::MeteoraDammV2.as_str(),
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx_error)?;

        rows.into_iter().map(CreatorBirths::try_from).collect()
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
