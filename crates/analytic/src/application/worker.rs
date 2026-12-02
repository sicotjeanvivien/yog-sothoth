//! The loop: a cycle at startup, then one every interval, until the stop.

use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use tokio::time::MissedTickBehavior;
use tokio_util::sync::CancellationToken;
use yog_bootstrap::Heartbeat;
use yog_core::RepositoryResult;
use yog_core::domain::{
    AnalyticRepository, CycleOutcome, CycleWrite, LockedReading, TvlMeasure, last_closed_hour,
};

use super::{log, metrics};

pub(crate) struct AnalyticWorker {
    repository: Arc<dyn AnalyticRepository>,
    heartbeat: Option<Arc<dyn Heartbeat>>,
    interval: Duration,
    /// Forgotten at a restart: an hour lost across one is never signalled, its failures only
    /// logged and counted.
    unread_hour: Option<UnreadHour>,
}

/// A closed hour still without its locked reading, and whether its last try found no TVL.
#[derive(Debug, Clone, Copy)]
struct UnreadHour {
    hour: DateTime<Utc>,
    without_tvl: bool,
}

impl AnalyticWorker {
    pub(crate) fn new(
        repository: Arc<dyn AnalyticRepository>,
        heartbeat: Option<Arc<dyn Heartbeat>>,
        interval: Duration,
    ) -> Self {
        Self {
            repository,
            heartbeat,
            interval,
            unread_hour: None,
        }
    }

    /// A stop drops the cycle in flight, and its transaction with it: the next
    /// start writes it again.
    pub(crate) async fn run(mut self, shutdown: CancellationToken) {
        let mut ticker = tokio::time::interval(self.interval);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        log::started(self.interval, self.heartbeat.is_some());
        loop {
            tokio::select! {
                // ⚠️ A stop that arrives with a tick due must not start a cycle.
                biased;
                () = shutdown.cancelled() => break,
                _ = async {
                    ticker.tick().await;
                    self.run_cycle(Utc::now()).await
                } => {}
            }
        }
        log::stopped();
    }

    /// The cycle, then the TVL measure whatever the cycle did — it reads the pools' current
    /// state, not what the cycle writes — then its locked reading, whatever the measure did.
    pub(crate) async fn run_cycle(&mut self, now: DateTime<Utc>) -> RepositoryResult<CycleOutcome> {
        let written = self.write_cycle(now).await;
        // ⚠️ Its own clock, not the cycle's: a long cycle would date the pools' state minutes early.
        let measured_at = Utc::now();
        let hour = last_closed_hour(measured_at);
        let lost = self.lost_hour(hour);
        let measured = self.measure_tvl(hour, measured_at).await;
        // ⚠️ Always rewrites unread_hour: what makes a lost hour signalled once.
        self.write_locked_reading(hour).await;
        self.report(&written, &measured, lost).await;
        written
    }

    async fn write_cycle(&self, now: DateTime<Utc>) -> RepositoryResult<CycleOutcome> {
        let started = Instant::now();
        let written = self.plan_and_write(now).await;
        let elapsed = started.elapsed();
        match &written {
            Ok(outcome) => {
                metrics::record_cycle("written", elapsed);
                metrics::record_frozen(outcome.hours_frozen);
                log::written(outcome, elapsed);
            }
            Err(error) => {
                metrics::record_cycle("failed", elapsed);
                log::failed(error, elapsed);
            }
        }
        written
    }

    async fn measure_tvl(
        &self,
        hour: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> RepositoryResult<TvlMeasure> {
        let started = Instant::now();
        let measured = self.repository.measure_tvl(hour, now).await;
        let elapsed = started.elapsed();
        match &measured {
            Ok(TvlMeasure::Measured) => {
                metrics::record_tvl("measured", elapsed);
                log::tvl_measured(hour, elapsed);
            }
            Ok(TvlMeasure::AlreadyMeasured) => {}
            Err(error) => {
                metrics::record_tvl("failed", elapsed);
                log::tvl_failed(hour, error, elapsed);
            }
        }
        measured
    }

    /// The hour left unread, once the last closed hour is another: it can no longer be read.
    fn lost_hour(&self, hour: DateTime<Utc>) -> Option<UnreadHour> {
        let lost = self.unread_hour.filter(|unread| unread.hour != hour)?;
        log::locked_lost(lost.hour, lost.without_tvl);
        Some(lost)
    }

    /// A failure is logged and counted, not signalled: the next cycle of the hour tries again.
    async fn write_locked_reading(&mut self, hour: DateTime<Utc>) {
        let started = Instant::now();
        let read = self.repository.write_locked_reading(hour, Utc::now()).await;
        let elapsed = started.elapsed();
        self.unread_hour = match read {
            Ok(LockedReading::Written) => {
                metrics::record_locked("written", elapsed);
                log::locked_written(hour, elapsed);
                None
            }
            Ok(LockedReading::AlreadyWritten) => None,
            Ok(LockedReading::WithoutTvl) => Some(UnreadHour {
                hour,
                without_tvl: true,
            }),
            Err(error) => {
                metrics::record_locked("failed", elapsed);
                log::locked_failed(hour, &error, elapsed);
                Some(UnreadHour {
                    hour,
                    without_tvl: false,
                })
            }
        };
    }

    /// A failure when an hour was lost, the cycle failed or the measure failed, in that order:
    /// the loss is signalled once, the other two again at the next cycle.
    async fn report(
        &self,
        written: &RepositoryResult<CycleOutcome>,
        measured: &RepositoryResult<TvlMeasure>,
        lost: Option<UnreadHour>,
    ) {
        let Some(heartbeat) = &self.heartbeat else {
            return;
        };
        if let Some(lost) = lost {
            let without_tvl = if lost.without_tvl { " had no TVL" } else { "" };
            heartbeat
                .report_failure(&format!("locked reading lost: {}{without_tvl}", lost.hour))
                .await;
            return;
        }
        match (written, measured) {
            (Ok(_), Ok(_)) => heartbeat.report_success().await,
            (Err(error), _) => {
                heartbeat
                    .report_failure(&format!("cycle failed: {error}"))
                    .await;
            }
            (Ok(_), Err(error)) => {
                heartbeat
                    .report_failure(&format!("TVL measure failed: {error}"))
                    .await;
            }
        }
    }

    async fn plan_and_write(&self, now: DateTime<Utc>) -> RepositoryResult<CycleOutcome> {
        let progress = self.repository.progress().await?;
        self.repository
            .write_cycle(&CycleWrite::plan(now, progress))
            .await
    }
}

#[cfg(test)]
#[path = "worker_tests.rs"]
mod tests;
