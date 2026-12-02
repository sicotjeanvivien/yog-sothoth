use super::recorded_read::PeriodRead;
use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use std::sync::Mutex;
use yog_core::RepositoryResult;
use yog_core::domain::{
    ClaimKind, ClaimTotals, ClaimTotalsLookup, FrozenPeriod, Protocol, ProtocolBucket,
    TranchePeriod,
};

/// A `ClaimTotalsLookup` measured from `since`, answering zero claims, which records the period
/// and the protocol of each read.
#[derive(Default)]
pub(crate) struct MockClaimTotalsRepo {
    pub(crate) widths: Mutex<Vec<TimeDelta>>,
    pub(crate) since: Option<DateTime<Utc>>,
    pub(crate) reads: Mutex<Vec<PeriodRead>>,
    pub(crate) tranche_reads: Mutex<Vec<(&'static str, ClaimKind, TranchePeriod)>>,
}

impl MockClaimTotalsRepo {
    fn totals(&self, name: &'static str, period: &FrozenPeriod, protocol: Protocol) -> ClaimTotals {
        self.reads
            .lock()
            .unwrap()
            .push((name, *period, Some(protocol)));
        ClaimTotals {
            claims: 0,
            claims_valued: 0,
            amount_usd: rust_decimal::Decimal::ZERO,
            owners: 0,
        }
    }
}

#[async_trait]
impl ClaimTotalsLookup for MockClaimTotalsRepo {
    async fn find_measured_since(&self, _: Protocol) -> RepositoryResult<Option<DateTime<Utc>>> {
        Ok(self.since)
    }
    async fn find_position_fee_claim_totals(
        &self,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<ClaimTotals> {
        Ok(self.totals("position_fee_claim_totals", period, protocol))
    }
    async fn find_reward_claim_totals(
        &self,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<ClaimTotals> {
        Ok(self.totals("reward_claim_totals", period, protocol))
    }
    async fn find_totals_in_tranches(
        &self,
        kind: ClaimKind,
        period: &TranchePeriod,
        _: Protocol,
    ) -> RepositoryResult<ClaimTotals> {
        let read = ("claim_totals", kind, *period);
        self.tranche_reads.lock().unwrap().push(read);
        Ok(ClaimTotals {
            claims: 0,
            claims_valued: 0,
            amount_usd: rust_decimal::Decimal::ZERO,
            owners: 0,
        })
    }
    async fn list_hourly(
        &self,
        kind: ClaimKind,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<ClaimTotals>>> {
        let name = match kind {
            ClaimKind::PositionFee => "position_fee_claim_hourly",
            ClaimKind::Reward => "reward_claim_hourly",
        };
        self.reads
            .lock()
            .unwrap()
            .push((name, *period, Some(protocol)));
        Ok(vec![])
    }
    async fn list_buckets(
        &self,
        kind: ClaimKind,
        period: &FrozenPeriod,
        width: TimeDelta,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<ClaimTotals>>> {
        self.widths.lock().unwrap().push(width);
        let name = match kind {
            ClaimKind::PositionFee => "position_fee_claim_buckets",
            ClaimKind::Reward => "reward_claim_buckets",
        };
        self.reads
            .lock()
            .unwrap()
            .push((name, *period, Some(protocol)));
        Ok(vec![])
    }
    async fn list_tranches(
        &self,
        kind: ClaimKind,
        period: &TranchePeriod,
        _: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<ClaimTotals>>> {
        let read = ("claim_tranches", kind, *period);
        self.tranche_reads.lock().unwrap().push(read);
        Ok(vec![])
    }
}
