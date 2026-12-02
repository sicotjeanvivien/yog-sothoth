use super::recorded_read::PeriodRead;
use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use std::sync::Mutex;
use yog_core::domain::{
    FrozenPeriod, LiquidityFlows, LiquidityMove, LiquidityMoveCursor, LiquidityMoveList,
    LiquidityMoveLookup, LiquidityMoveOrder, LiquidityTotals, Protocol, ProtocolBucket,
    TranchePeriod, Window,
};
use yog_core::{Page, RepositoryResult};

/// A `LiquidityMoveLookup` measured from `since`, answering nothing, which records the period
/// and the scope of each read.
#[derive(Default)]
pub(crate) struct MockLiquidityMoveRepo {
    pub(crate) widths: Mutex<Vec<TimeDelta>>,
    pub(crate) since: Option<DateTime<Utc>>,
    pub(crate) reads: Mutex<Vec<PeriodRead>>,
    pub(crate) tranche_reads: Mutex<Vec<(&'static str, TranchePeriod)>>,
}

impl MockLiquidityMoveRepo {
    fn record(&self, name: &'static str, period: &FrozenPeriod, protocol: Option<Protocol>) {
        self.reads.lock().unwrap().push((name, *period, protocol));
    }
}

#[async_trait]
impl LiquidityMoveLookup for MockLiquidityMoveRepo {
    async fn find_measured_since(&self, _: Protocol) -> RepositoryResult<Option<DateTime<Utc>>> {
        Ok(self.since)
    }
    async fn find_totals(
        &self,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<Option<LiquidityTotals>> {
        self.record("liquidity_totals", period, Some(protocol));
        Ok(None)
    }
    async fn list_hourly(
        &self,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<LiquidityFlows>>> {
        self.record("liquidity_hourly", period, Some(protocol));
        Ok(vec![])
    }
    async fn list_buckets(
        &self,
        period: &FrozenPeriod,
        width: TimeDelta,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<LiquidityFlows>>> {
        self.widths.lock().unwrap().push(width);
        self.record("liquidity_buckets", period, Some(protocol));
        Ok(vec![])
    }
    async fn find_totals_in_tranches(
        &self,
        period: &TranchePeriod,
        _: Protocol,
    ) -> RepositoryResult<LiquidityTotals> {
        self.tranche_reads
            .lock()
            .unwrap()
            .push(("liquidity_totals", *period));
        Ok(LiquidityTotals {
            flows: LiquidityFlows {
                created_usd: rust_decimal::Decimal::ZERO,
                added_usd: rust_decimal::Decimal::ZERO,
                removed_usd: rust_decimal::Decimal::ZERO,
                moves: 0,
                moves_valued: 0,
            },
            owners: 0,
        })
    }
    async fn list_tranches(
        &self,
        period: &TranchePeriod,
        _: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<LiquidityFlows>>> {
        self.tranche_reads
            .lock()
            .unwrap()
            .push(("liquidity_tranches", *period));
        Ok(vec![])
    }
    async fn list_moves(
        &self,
        period: &FrozenPeriod,
        _: Window,
        _: LiquidityMoveList,
        _: LiquidityMoveOrder,
        _: Option<LiquidityMoveCursor>,
        _: i64,
    ) -> RepositoryResult<Page<LiquidityMove>> {
        self.record("moves", period, None);
        Ok(Page::empty())
    }
    async fn list_moves_in_tranches(
        &self,
        period: &TranchePeriod,
        _: Window,
        _: LiquidityMoveList,
        _: LiquidityMoveOrder,
        _: Option<LiquidityMoveCursor>,
        _: i64,
    ) -> RepositoryResult<Page<LiquidityMove>> {
        self.tranche_reads
            .lock()
            .unwrap()
            .push(("moves_in_tranches", *period));
        Ok(Page::empty())
    }
}
