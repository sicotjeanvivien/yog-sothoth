use async_trait::async_trait;
use chrono::TimeDelta;
use std::sync::Mutex;
use yog_core::RepositoryResult;
use yog_core::domain::{
    FrozenPeriod, PoolCreations, PoolCreationsLookup, Protocol, ProtocolBucket,
    ProtocolPoolCreations, TranchePeriod,
};

/// A `PoolCreationsLookup` that answers nothing and records each read and each bucket's width.
#[derive(Default)]
pub(crate) struct MockPoolCreationsRepo {
    pub(crate) reads: Mutex<Vec<&'static str>>,
    pub(crate) widths: Mutex<Vec<TimeDelta>>,
}

#[async_trait]
impl PoolCreationsLookup for MockPoolCreationsRepo {
    async fn list_totals(
        &self,
        _: &FrozenPeriod,
        _: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolPoolCreations>> {
        self.reads.lock().unwrap().push("totals");
        Ok(vec![])
    }
    async fn list_hourly(
        &self,
        _: &FrozenPeriod,
        _: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<PoolCreations>>> {
        self.reads.lock().unwrap().push("hourly");
        Ok(vec![])
    }
    async fn list_buckets(
        &self,
        _: &FrozenPeriod,
        width: TimeDelta,
        _: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<PoolCreations>>> {
        self.reads.lock().unwrap().push("buckets");
        self.widths.lock().unwrap().push(width);
        Ok(vec![])
    }
    async fn list_totals_in_tranches(
        &self,
        _: &TranchePeriod,
        _: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolPoolCreations>> {
        self.reads.lock().unwrap().push("totals_in_tranches");
        Ok(vec![])
    }
    async fn list_tranches(
        &self,
        _: &TranchePeriod,
        _: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<PoolCreations>>> {
        self.reads.lock().unwrap().push("tranches");
        Ok(vec![])
    }
}
