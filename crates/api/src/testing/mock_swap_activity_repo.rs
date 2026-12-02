use super::recorded_read::PeriodRead;
use async_trait::async_trait;
use chrono::TimeDelta;
use solana_pubkey::Pubkey;
use std::sync::Mutex;
use yog_core::RepositoryResult;
use yog_core::domain::{
    FrozenPeriod, PoolSwapBucket, Protocol, ProtocolBucket, ProtocolSwapActivity, SwapActivity,
    SwapActivityLookup, TranchePeriod, Window,
};

/// A `SwapActivityLookup` answering `totals` to the protocols' totals reads, nothing to the others;
/// it records the period and the scope of each read.
#[derive(Default)]
pub(crate) struct MockSwapActivityRepo {
    pub(crate) totals: Vec<ProtocolSwapActivity>,
    pub(crate) widths: Mutex<Vec<TimeDelta>>,
    pub(crate) reads: Mutex<Vec<PeriodRead>>,
    pub(crate) tranche_reads: Mutex<Vec<(&'static str, TranchePeriod, Option<Protocol>)>>,
}

impl MockSwapActivityRepo {
    fn record(&self, name: &'static str, period: &FrozenPeriod, protocol: Option<Protocol>) {
        self.reads.lock().unwrap().push((name, *period, protocol));
    }
}

#[async_trait]
impl SwapActivityLookup for MockSwapActivityRepo {
    async fn find_protocol_totals(
        &self,
        period: &FrozenPeriod,
        _: Window,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolSwapActivity>> {
        self.record("swap_totals", period, protocol);
        Ok(self.totals.clone())
    }
    async fn list_protocol_hourly(
        &self,
        period: &FrozenPeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<SwapActivity>>> {
        self.record("swap_hourly", period, protocol);
        Ok(vec![])
    }
    async fn list_protocol_buckets(
        &self,
        period: &FrozenPeriod,
        width: TimeDelta,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<SwapActivity>>> {
        self.widths.lock().unwrap().push(width);
        self.record("swap_buckets", period, protocol);
        Ok(vec![])
    }
    async fn find_protocol_totals_in_tranches(
        &self,
        period: &TranchePeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolSwapActivity>> {
        let read = ("swap_totals", *period, protocol);
        self.tranche_reads.lock().unwrap().push(read);
        Ok(self.totals.clone())
    }
    async fn list_protocol_tranches(
        &self,
        period: &TranchePeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<SwapActivity>>> {
        let read = ("swap_tranches", *period, protocol);
        self.tranche_reads.lock().unwrap().push(read);
        Ok(vec![])
    }
    async fn find_pool_totals(
        &self,
        period: &FrozenPeriod,
        _: Pubkey,
    ) -> RepositoryResult<Option<SwapActivity>> {
        self.record("pool_swap_totals", period, None);
        Ok(None)
    }
    async fn list_pool_hourly(
        &self,
        period: &FrozenPeriod,
        _: Pubkey,
    ) -> RepositoryResult<Vec<PoolSwapBucket>> {
        self.record("pool_swap_hourly", period, None);
        Ok(vec![])
    }
    async fn list_pool_buckets(
        &self,
        period: &FrozenPeriod,
        width: TimeDelta,
        _: Pubkey,
    ) -> RepositoryResult<Vec<PoolSwapBucket>> {
        self.widths.lock().unwrap().push(width);
        self.record("pool_swap_buckets", period, None);
        Ok(vec![])
    }
    async fn find_pool_totals_in_tranches(
        &self,
        period: &TranchePeriod,
        _: Pubkey,
    ) -> RepositoryResult<Option<SwapActivity>> {
        let read = ("pool_swap_totals", *period, None);
        self.tranche_reads.lock().unwrap().push(read);
        Ok(None)
    }
    async fn list_pool_tranches(
        &self,
        period: &TranchePeriod,
        _: Pubkey,
    ) -> RepositoryResult<Vec<PoolSwapBucket>> {
        let read = ("pool_swap_tranches", *period, None);
        self.tranche_reads.lock().unwrap().push(read);
        Ok(vec![])
    }
}
