//! The first deposits of positions written by yog-analytic: a protocol's totals and series over a
//! period. Their coverage starts at the first tranche their writer wrote.

use std::sync::Arc;

use yog_core::{
    RepositoryResult,
    domain::{
        PositionFirstDeposits, PositionFirstDepositsLookup, Protocol, ProtocolActivityLookup,
        ProtocolBucket, Window,
    },
};

use super::period::{
    BucketPeriod, DrawnPeriod, Measured, PeriodBounds, ReadPeriod, SeriesInterval,
    build_read_period,
};

pub(crate) struct PositionFirstDepositsService {
    hours: Arc<dyn ProtocolActivityLookup>,
    deposits: Arc<dyn PositionFirstDepositsLookup>,
}

impl PositionFirstDepositsService {
    pub(crate) fn new(
        hours: Arc<dyn ProtocolActivityLookup>,
        deposits: Arc<dyn PositionFirstDepositsLookup>,
    ) -> Self {
        Self { hours, deposits }
    }

    /// `protocol`'s first deposits over `window`; no row while they do not cover it whole.
    pub(crate) async fn get_totals(
        &self,
        window: Window,
        protocol: Protocol,
    ) -> RepositoryResult<Measured<Vec<PositionFirstDeposits>, ReadPeriod>> {
        let period = match build_read_period(self.hours.as_ref(), window, None).await? {
            Some(facts) => {
                let since = self.deposits.find_measured_since(protocol).await?;
                Some(facts.measured_from(since))
            }
            None => None,
        };
        let items = match &period {
            Some(ReadPeriod::Frozen(p)) if p.is_covered() => {
                vec![self.deposits.find_totals(p, protocol).await?]
            }
            Some(ReadPeriod::Tranche(p)) if p.is_covered() => {
                vec![self.deposits.find_totals_in_tranches(p, protocol).await?]
            }
            _ => Vec::new(),
        };
        Ok(Measured { period, items })
    }

    /// `protocol`'s first deposits of `window` by `interval`, from their coverage.
    pub(crate) async fn list_series(
        &self,
        window: Window,
        interval: SeriesInterval,
        protocol: Protocol,
    ) -> RepositoryResult<Measured<Vec<ProtocolBucket<PositionFirstDeposits>>, DrawnPeriod>> {
        let Some(facts) = build_read_period(self.hours.as_ref(), window, None).await? else {
            return Ok(Measured {
                period: None,
                items: Vec::new(),
            });
        };
        let since = self.deposits.find_measured_since(protocol).await?;
        let period = facts.measured_from(since);
        let items = match (&period, interval.frozen_bucket()) {
            (ReadPeriod::Tranche(p), None) => self.deposits.list_tranches(p, protocol).await?,
            (ReadPeriod::Frozen(p), Some(BucketPeriod::Hour)) => {
                self.deposits.list_hourly(p, protocol).await?
            }
            (ReadPeriod::Frozen(p), Some(bucket)) => {
                self.deposits
                    .list_buckets(p, bucket.width(), protocol)
                    .await?
            }
            _ => Vec::new(),
        };
        Ok(Measured {
            period: Some(DrawnPeriod {
                period,
                facts_since: facts.covered_since(),
            }),
            items,
        })
    }
}

#[cfg(test)]
#[path = "tests/position_first_deposits_service_tests.rs"]
mod tests;
