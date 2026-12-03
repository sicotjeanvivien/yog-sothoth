use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use std::sync::Mutex;
use yog_core::RepositoryResult;
use yog_core::domain::{
    FrozenPeriod, PositionFirstDeposits, PositionFirstDepositsLookup, Protocol, ProtocolBucket,
    TranchePeriod,
};

/// A `PositionFirstDepositsLookup` measured from `since`, answering no deposit, which records
/// the name of each read and the width of each bucket.
#[derive(Default)]
pub(crate) struct MockPositionFirstDepositsRepo {
    pub(crate) since: Option<DateTime<Utc>>,
    pub(crate) reads: Mutex<Vec<&'static str>>,
    pub(crate) widths: Mutex<Vec<TimeDelta>>,
}

fn none() -> PositionFirstDeposits {
    PositionFirstDeposits {
        deposits: 0,
        deposits_valued: 0,
        mean_usd: None,
        median_usd: None,
    }
}

impl MockPositionFirstDepositsRepo {
    fn read(&self, name: &'static str) {
        self.reads.lock().unwrap().push(name);
    }
}

#[async_trait]
impl PositionFirstDepositsLookup for MockPositionFirstDepositsRepo {
    async fn find_measured_since(&self, _: Protocol) -> RepositoryResult<Option<DateTime<Utc>>> {
        Ok(self.since)
    }
    async fn find_totals(
        &self,
        _: &FrozenPeriod,
        _: Protocol,
    ) -> RepositoryResult<PositionFirstDeposits> {
        self.read("totals");
        Ok(none())
    }
    async fn find_totals_in_tranches(
        &self,
        _: &TranchePeriod,
        _: Protocol,
    ) -> RepositoryResult<PositionFirstDeposits> {
        self.read("totals_in_tranches");
        Ok(none())
    }
    async fn list_hourly(
        &self,
        _: &FrozenPeriod,
        _: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>> {
        self.read("hourly");
        Ok(Vec::new())
    }
    async fn list_buckets(
        &self,
        _: &FrozenPeriod,
        width: TimeDelta,
        _: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>> {
        self.read("buckets");
        self.widths.lock().unwrap().push(width);
        Ok(Vec::new())
    }
    async fn list_tranches(
        &self,
        _: &TranchePeriod,
        _: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>> {
        self.read("tranches");
        Ok(Vec::new())
    }
}
