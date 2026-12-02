//! The analytic tables' repository trait — yog-analytic is its only writer.

use async_trait::async_trait;

use chrono::{DateTime, Utc};

use super::{AnalyticProgress, CycleOutcome, CycleWrite, LockedReading, TvlMeasure};
use crate::RepositoryResult;

/// Reads how far the analytic tables go, writes one cycle into them, measures the TVL and
/// writes its locked reading.
#[async_trait]
pub trait AnalyticRepository: Send + Sync {
    async fn progress(&self) -> RepositoryResult<AnalyticProgress>;

    /// All of `cycle` or nothing. A frozen hour is left as it is, whatever
    /// range the cycle names.
    async fn write_cycle(&self, cycle: &CycleWrite) -> RepositoryResult<CycleOutcome>;

    /// Every protocol's current TVL and its discovered part, written to `hour` unless it already
    /// holds one; apart from any cycle, so that a failed measure costs no freeze.
    async fn measure_tvl(
        &self,
        hour: DateTime<Utc>,
        at: DateTime<Utc>,
    ) -> RepositoryResult<TvlMeasure>;

    /// The liquidity locked at `at`, written to `hour`'s TVL unless it already holds it; apart
    /// from the TVL, so that a failed reading costs the hour nothing but itself.
    async fn write_locked_reading(
        &self,
        hour: DateTime<Utc>,
        at: DateTime<Utc>,
    ) -> RepositoryResult<LockedReading>;
}
