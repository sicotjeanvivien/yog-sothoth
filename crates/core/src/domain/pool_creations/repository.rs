use async_trait::async_trait;
use chrono::TimeDelta;

use super::{CreatorBirths, CreatorBirthsCursor, PoolCreations, ProtocolPoolCreations};
use crate::domain::{FrozenPeriod, Protocol, ProtocolBucket, TranchePeriod, Window};
use crate::{Page, RepositoryResult};

/// The pools created, by protocol, under the same period rules as
/// [`SwapActivityLookup`](crate::domain::SwapActivityLookup).
#[async_trait]
pub trait PoolCreationsLookup: Send + Sync {
    async fn list_totals(
        &self,
        period: &FrozenPeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolPoolCreations>>;

    async fn list_hourly(
        &self,
        period: &FrozenPeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<PoolCreations>>>;

    async fn list_buckets(
        &self,
        period: &FrozenPeriod,
        width: TimeDelta,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<PoolCreations>>>;

    /// The pools created in `period`, counted from the creations themselves.
    async fn list_totals_in_tranches(
        &self,
        period: &TranchePeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolPoolCreations>>;

    /// The tranches of `period`, oldest first, 0 for one without a creation.
    async fn list_tranches(
        &self,
        period: &TranchePeriod,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolBucket<PoolCreations>>>;

    /// The protocol's creators of `period`, the most pools first, ties by address, after `cursor`.
    async fn list_by_creator(
        &self,
        protocol: Protocol,
        period: &FrozenPeriod,
        window: Window,
        cursor: Option<CreatorBirthsCursor>,
        limit: i64,
    ) -> RepositoryResult<Page<CreatorBirths>>;

    /// As [`list_by_creator`](Self::list_by_creator), counted from the creations themselves.
    async fn list_by_creator_in_tranches(
        &self,
        protocol: Protocol,
        period: &TranchePeriod,
        window: Window,
        cursor: Option<CreatorBirthsCursor>,
        limit: i64,
    ) -> RepositoryResult<Page<CreatorBirths>>;
}
