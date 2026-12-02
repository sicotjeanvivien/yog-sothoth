use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use std::sync::Mutex;
use yog_core::domain::{
    FrozenPeriod, Protocol, ProtocolBucket, RotationRun, RotationRunCursor, RotationRunLookup,
    RotationRunOrder, RotationRunScope, RotationRunTotals, RunSplit, TranchePeriod, Window,
};
use yog_core::{Page, RepositoryResult};

/// A `RotationRunLookup` set by each test: when the tranches were written through, when the
/// rotation was measured since, the scope and end each list was read with, and the hour each
/// series of bars is split from.
#[derive(Default)]
pub(crate) struct MockRotationRunRepo {
    pub(crate) widths: Mutex<Vec<TimeDelta>>,
    pub(crate) written_through: Option<DateTime<Utc>>,
    pub(crate) measured_since: Option<DateTime<Utc>>,
    pub(crate) lists: Mutex<Vec<(RotationRunScope, TranchePeriod)>>,
    pub(crate) splits_since: Mutex<Vec<Option<DateTime<Utc>>>>,
    pub(crate) tranche_splits: Mutex<Vec<(TranchePeriod, Option<DateTime<Utc>>)>>,
}

#[async_trait]
impl RotationRunLookup for MockRotationRunRepo {
    async fn find_measured_since(&self, _: Protocol) -> RepositoryResult<Option<DateTime<Utc>>> {
        Ok(self.measured_since)
    }

    async fn find_written_through(&self) -> RepositoryResult<Option<DateTime<Utc>>> {
        Ok(self.written_through)
    }

    async fn find_totals(
        &self,
        _: &TranchePeriod,
        _: Protocol,
    ) -> RepositoryResult<RotationRunTotals> {
        Ok(RotationRunTotals {
            runs: 0,
            pools: 0,
            in_progress: 0,
            median_duration_seconds: None,
            p90_duration_seconds: None,
            volume_usd: rust_decimal::Decimal::ZERO,
            first_hour: None,
        })
    }

    async fn list_runs(
        &self,
        period: &TranchePeriod,
        _: Window,
        scope: RotationRunScope,
        _: RotationRunOrder,
        _: Option<RotationRunCursor>,
        _: i64,
    ) -> RepositoryResult<Page<RotationRun>> {
        self.lists.lock().unwrap().push((scope, *period));
        Ok(Page::empty())
    }

    async fn list_hourly(
        &self,
        _: &FrozenPeriod,
        runs_since: Option<DateTime<Utc>>,
        _: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<RunSplit>>> {
        self.splits_since.lock().unwrap().push(runs_since);
        Ok(Vec::new())
    }

    async fn list_buckets(
        &self,
        _: &FrozenPeriod,
        width: TimeDelta,
        runs_since: Option<DateTime<Utc>>,
        _: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<RunSplit>>> {
        self.widths.lock().unwrap().push(width);
        self.splits_since.lock().unwrap().push(runs_since);
        Ok(Vec::new())
    }
    async fn list_tranches(
        &self,
        period: &TranchePeriod,
        runs_since: Option<DateTime<Utc>>,
        _: Protocol,
    ) -> RepositoryResult<Vec<ProtocolBucket<RunSplit>>> {
        self.tranche_splits
            .lock()
            .unwrap()
            .push((*period, runs_since));
        Ok(Vec::new())
    }
}
