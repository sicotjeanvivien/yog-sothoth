use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};

use super::PositionFirstDeposits;
use crate::RepositoryResult;
use crate::domain::{FrozenPeriod, Protocol, ProtocolBucket, TranchePeriod};

/// The valued first deposits. ⚠️ Measured from a later tranche than the swaps: every read takes
/// its period from [`Self::find_measured_since`], not from the facts.
#[async_trait]
pub trait PositionFirstDepositsLookup: Send + Sync {
    /// The first tranche whose first deposits `protocol`'s writer wrote; `None` before it did.
    async fn find_measured_since(
        &self,
        protocol: Protocol,
    ) -> RepositoryResult<Option<DateTime<Utc>>>;

    async fn find_totals(
        &self,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<PositionFirstDeposits>;

    /// The first deposits over the tranches of `period`.
    async fn find_totals_in_tranches(
        &self,
        period: &TranchePeriod,
        protocol: Protocol,
    ) -> RepositoryResult<PositionFirstDeposits>;

    /// The first deposits by frozen hour of `period`, from its coverage, 0 in an hour without.
    async fn list_hourly(
        &self,
        period: &FrozenPeriod,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>>;

    /// The same by `width` ending at the period's `as_of`.
    async fn list_buckets(
        &self,
        period: &FrozenPeriod,
        width: TimeDelta,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>>;

    /// The same by tranche of `period`.
    async fn list_tranches(
        &self,
        period: &TranchePeriod,
        protocol: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<PositionFirstDeposits>>>;
}
