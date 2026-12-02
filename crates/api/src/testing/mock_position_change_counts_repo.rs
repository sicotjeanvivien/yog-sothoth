use async_trait::async_trait;
use chrono::TimeDelta;
use std::sync::Mutex;
use yog_core::RepositoryResult;
use yog_core::domain::{
    FrozenPeriod, PositionChangeCounts, PositionChangeCountsLookup, Protocol, ProtocolBucket,
    TranchePeriod,
};

/// A `PositionChangeCountsLookup` answering zero changes, which records each period it reads.
#[derive(Default)]
pub(crate) struct MockPositionChangeCountsRepo {
    pub(crate) widths: Mutex<Vec<TimeDelta>>,
    pub(crate) reads: Mutex<Vec<FrozenPeriod>>,
    pub(crate) series_reads: Mutex<Vec<&'static str>>,
    pub(crate) tranche_reads: Mutex<Vec<TranchePeriod>>,
}

#[async_trait]
impl PositionChangeCountsLookup for MockPositionChangeCountsRepo {
    async fn find_totals(
        &self,
        period: &FrozenPeriod,
        _: Protocol,
    ) -> RepositoryResult<Option<PositionChangeCounts>> {
        self.reads.lock().unwrap().push(*period);
        Ok(Some(PositionChangeCounts {
            opened: 0,
            vesting_locks: 0,
            permanent_locks: 0,
            splits: 0,
            closed: 0,
        }))
    }
    async fn find_totals_in_tranches(
        &self,
        period: &TranchePeriod,
        _: Protocol,
    ) -> RepositoryResult<Option<PositionChangeCounts>> {
        self.tranche_reads.lock().unwrap().push(*period);
        Ok(None)
    }
    async fn list_hourly(
        &self,
        _: &FrozenPeriod,
        _: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionChangeCounts>>> {
        self.series_reads.lock().unwrap().push("position_hourly");
        Ok(vec![])
    }
    async fn list_buckets(
        &self,
        _: &FrozenPeriod,
        width: TimeDelta,
        _: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionChangeCounts>>> {
        self.widths.lock().unwrap().push(width);
        self.series_reads.lock().unwrap().push("position_buckets");
        Ok(vec![])
    }
    async fn list_tranches(
        &self,
        period: &TranchePeriod,
        _: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionChangeCounts>>> {
        self.series_reads.lock().unwrap().push("position_tranches");
        self.tranche_reads.lock().unwrap().push(*period);
        Ok(vec![])
    }
}
