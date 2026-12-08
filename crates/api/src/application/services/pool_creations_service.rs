//! The pools created over a frozen period, for every protocol or one protocol, and a protocol's
//! creators ranked.

use std::sync::Arc;

use chrono::TimeDelta;
use yog_core::{
    Page, RepositoryError, RepositoryResult,
    domain::{
        CreatorBirths, CreatorBirthsCursor, PoolCreations, PoolCreationsLookup, Protocol,
        ProtocolActivityLookup, ProtocolBucket, ProtocolPoolCreations, Window,
    },
};

use super::period::{
    BucketPeriod, CURSOR_END_MARGIN, Measured, PeriodBounds, ReadPeriod, SeriesInterval,
    build_frozen_period, build_last_hour, build_read_period,
};

/// Why a page of creators is not read.
#[derive(Debug)]
pub(crate) enum CreatorBirthsError {
    Repository(RepositoryError),
    /// The cursor's end is past the period's, more than the margin behind it, or off its step.
    CursorRefused,
}

impl From<RepositoryError> for CreatorBirthsError {
    fn from(err: RepositoryError) -> Self {
        Self::Repository(err)
    }
}

pub(crate) struct PoolCreationsService {
    hours: Arc<dyn ProtocolActivityLookup>,
    pool_creations: Arc<dyn PoolCreationsLookup>,
}

impl PoolCreationsService {
    pub(crate) fn new(
        hours: Arc<dyn ProtocolActivityLookup>,
        pool_creations: Arc<dyn PoolCreationsLookup>,
    ) -> Self {
        Self {
            hours,
            pool_creations,
        }
    }

    /// Totals: nothing for a period the facts do not cover whole.
    pub(crate) async fn get_pool_creation_totals(
        &self,
        window: Window,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Measured<Vec<ProtocolPoolCreations>, ReadPeriod>> {
        let period = build_read_period(self.hours.as_ref(), window, None).await?;
        let items = match &period {
            Some(ReadPeriod::Frozen(p)) if p.is_covered() => {
                self.pool_creations.list_totals(p, protocol).await?
            }
            Some(ReadPeriod::Tranche(p)) if p.is_covered() => {
                self.pool_creations
                    .list_totals_in_tranches(p, protocol)
                    .await?
            }
            _ => Vec::new(),
        };
        Ok(Measured { period, items })
    }

    /// The series of `window` at `interval`, under the rules of the swaps' series.
    pub(crate) async fn list_pool_creation_series(
        &self,
        window: Window,
        interval: SeriesInterval,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Measured<Vec<ProtocolBucket<PoolCreations>>, ReadPeriod>> {
        let Some(bucket) = interval.frozen_bucket() else {
            let period = build_last_hour(self.hours.as_ref()).await?;
            let items = match &period {
                Some(p) => self.pool_creations.list_tranches(p, protocol).await?,
                None => Vec::new(),
            };
            let period = period.map(ReadPeriod::Tranche);
            return Ok(Measured { period, items });
        };
        let measured = self
            .list_pool_creation_buckets(window, bucket, protocol)
            .await?;
        Ok(Measured {
            period: measured.period.map(ReadPeriod::Frozen),
            items: measured.items,
        })
    }

    pub(crate) async fn list_pool_creation_buckets(
        &self,
        window: Window,
        bucket: BucketPeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Measured<Vec<ProtocolBucket<PoolCreations>>>> {
        let period = build_frozen_period(self.hours.as_ref(), window, None).await?;
        let items = match (&period, bucket) {
            (Some(period), BucketPeriod::Hour) => {
                self.pool_creations.list_hourly(period, protocol).await?
            }
            (Some(period), bucket) => {
                self.pool_creations
                    .list_buckets(period, bucket.width(), protocol)
                    .await?
            }
            (None, _) => Vec::new(),
        };
        Ok(Measured { period, items })
    }

    /// `protocol`'s creators over `window`; a later page keeps the end its cursor carries.
    pub(crate) async fn list_creator_births(
        &self,
        window: Window,
        protocol: Protocol,
        cursor: Option<CreatorBirthsCursor>,
        limit: i64,
    ) -> Result<Measured<Page<CreatorBirths>, ReadPeriod>, CreatorBirthsError> {
        let period = match (
            build_read_period(self.hours.as_ref(), window, None).await?,
            &cursor,
        ) {
            (Some(period), Some(c)) => {
                let behind = period.as_of() - c.as_of;
                if behind < TimeDelta::zero()
                    || behind > CURSOR_END_MARGIN
                    || behind.num_seconds() % period.step().num_seconds() != 0
                {
                    return Err(CreatorBirthsError::CursorRefused);
                }
                Some(period.ending_at(c.as_of))
            }
            (period, _) => period,
        };
        let items = match &period {
            Some(ReadPeriod::Frozen(p)) if p.is_covered() => {
                self.pool_creations
                    .list_by_creator(protocol, p, window, cursor, limit)
                    .await?
            }
            Some(ReadPeriod::Tranche(p)) if p.is_covered() => {
                self.pool_creations
                    .list_by_creator_in_tranches(protocol, p, window, cursor, limit)
                    .await?
            }
            _ => Page::empty(),
        };
        Ok(Measured { period, items })
    }
}

#[cfg(test)]
#[path = "tests/pool_creations_service_tests.rs"]
mod tests;
