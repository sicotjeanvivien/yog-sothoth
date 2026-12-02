//! The worker against a scripted repository and a heartbeat that records
//! what it is told.

use std::sync::Mutex;

use async_trait::async_trait;
use chrono::TimeZone;
use yog_bootstrap::RecordingHeartbeat;
use yog_core::RepositoryError;
use yog_core::domain::AnalyticProgress;

use super::*;

fn at(hour: u32, minute: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 15, hour, minute, 0).unwrap()
}

const PROGRESS: AnalyticProgress = AnalyticProgress {
    first_hour: None,
    last_frozen: None,
    last_tranche: None,
};

/// Answers `progress`, `tvl` and `locked` as scripted, writes every cycle unless `refusal` is
/// set, and keeps the cycles, the TVL measures and the locked readings it was asked for.
struct ScriptedRepository {
    progress: RepositoryResult<AnalyticProgress>,
    refusal: Option<RepositoryError>,
    tvl: RepositoryResult<TvlMeasure>,
    locked: Mutex<RepositoryResult<LockedReading>>,
    readings: Mutex<Vec<DateTime<Utc>>>,
    cycles: Mutex<Vec<CycleWrite>>,
    /// When each cycle returned, by the wall clock.
    cycles_done: Mutex<Vec<DateTime<Utc>>>,
    measures: Mutex<Vec<(DateTime<Utc>, DateTime<Utc>)>>,
}

#[async_trait]
impl AnalyticRepository for ScriptedRepository {
    async fn progress(&self) -> RepositoryResult<AnalyticProgress> {
        self.progress.clone()
    }

    async fn write_cycle(&self, cycle: &CycleWrite) -> RepositoryResult<CycleOutcome> {
        self.cycles.lock().unwrap().push(*cycle);
        self.cycles_done.lock().unwrap().push(Utc::now());
        match &self.refusal {
            Some(error) => Err(error.clone()),
            None => Ok(CycleOutcome {
                written: *cycle,
                tranches_written: 0,
                pool_hours: 0,
                hours_frozen: 0,
            }),
        }
    }

    async fn measure_tvl(
        &self,
        hour: DateTime<Utc>,
        at: DateTime<Utc>,
    ) -> RepositoryResult<TvlMeasure> {
        self.measures.lock().unwrap().push((hour, at));
        self.tvl.clone()
    }

    async fn write_locked_reading(
        &self,
        hour: DateTime<Utc>,
        _at: DateTime<Utc>,
    ) -> RepositoryResult<LockedReading> {
        self.readings.lock().unwrap().push(hour);
        self.locked.lock().unwrap().clone()
    }
}

type Scripted = (
    AnalyticWorker,
    Arc<ScriptedRepository>,
    Arc<RecordingHeartbeat>,
);

fn worker(
    progress: RepositoryResult<AnalyticProgress>,
    refusal: Option<RepositoryError>,
) -> Scripted {
    measuring(progress, refusal, Ok(TvlMeasure::Measured))
}

fn measuring(
    progress: RepositoryResult<AnalyticProgress>,
    refusal: Option<RepositoryError>,
    tvl: RepositoryResult<TvlMeasure>,
) -> Scripted {
    let repository = Arc::new(ScriptedRepository {
        progress,
        refusal,
        tvl,
        locked: Mutex::new(Ok(LockedReading::Written)),
        readings: Mutex::new(Vec::new()),
        cycles: Mutex::new(Vec::new()),
        cycles_done: Mutex::new(Vec::new()),
        measures: Mutex::new(Vec::new()),
    });
    let heartbeat = Arc::new(RecordingHeartbeat::default());
    let worker = AnalyticWorker::new(
        repository.clone(),
        Some(heartbeat.clone()),
        Duration::from_secs(300),
    );
    (worker, repository, heartbeat)
}

fn signals(heartbeat: &RecordingHeartbeat) -> Vec<String> {
    heartbeat.signals.lock().unwrap().clone()
}

/// Against a cycle planned from another clock or another progress than the
/// ones the worker was given.
#[tokio::test]
async fn a_cycle_writes_what_the_plan_says_and_signals_success() {
    let progress = AnalyticProgress {
        first_hour: Some(at(9, 0)),
        last_frozen: Some(at(10, 0)),
        last_tranche: Some(at(10, 55)),
    };
    let (mut worker, repository, heartbeat) = worker(Ok(progress), None);

    worker.run_cycle(at(12, 30)).await.unwrap();

    assert_eq!(
        *repository.cycles.lock().unwrap(),
        [CycleWrite::plan(at(12, 30), progress)]
    );
    assert_eq!(signals(&heartbeat), ["success"]);
}

#[tokio::test]
async fn a_failed_write_signals_its_error() {
    let refused = RepositoryError::Backend("permission denied for table signals".into());
    let (mut worker, _, heartbeat) = worker(Ok(PROGRESS), Some(refused));

    assert!(worker.run_cycle(at(12, 30)).await.is_err());

    assert_eq!(signals(&heartbeat).len(), 1);
    assert!(
        signals(&heartbeat)[0].starts_with("failure: cycle failed:")
            && signals(&heartbeat)[0].contains("permission denied for table signals"),
        "{:?}",
        signals(&heartbeat)
    );
}

/// Against a cycle planned from a default progress when the read fails: it
/// would start the tables over at the current hour.
#[tokio::test]
async fn an_unreadable_progress_writes_nothing_and_signals_failure() {
    let unreachable = RepositoryError::Timeout("pool timed out".into());
    let (mut worker, repository, heartbeat) = worker(Err(unreachable), None);

    assert!(worker.run_cycle(at(12, 30)).await.is_err());

    assert!(repository.cycles.lock().unwrap().is_empty());
    assert!(signals(&heartbeat)[0].contains("pool timed out"));
}

/// Against the measure run only after a written cycle: during a run of failed cycles, the
/// closed hours would go without their TVL.
#[tokio::test]
async fn a_failed_cycle_still_measures_the_last_closed_hour() {
    let refused = RepositoryError::Backend("canceling statement due to statement timeout".into());
    let (mut worker, repository, _) = worker(Ok(PROGRESS), Some(refused));

    assert!(worker.run_cycle(at(12, 30)).await.is_err());

    let measures = repository.measures.lock().unwrap().clone();
    assert_eq!(measures.len(), 1);
    let (hour, measured_at) = measures[0];
    assert_eq!(hour, last_closed_hour(measured_at));
}

/// Against the measure dated by the cycle's clock: a long cycle would date the pools' state, read
/// after it, minutes early.
#[tokio::test]
async fn the_measure_is_dated_after_the_cycle() {
    let (mut worker, repository, _) = worker(Ok(PROGRESS), None);

    worker.run_cycle(at(12, 30)).await.unwrap();

    let cycle_done = repository.cycles_done.lock().unwrap()[0];
    let (_, measured_at) = repository.measures.lock().unwrap()[0];
    assert!(measured_at >= cycle_done, "{measured_at} < {cycle_done}");
}

/// Against the heartbeat following the cycle alone: a measure failing for good would never
/// reach the alarm.
#[tokio::test]
async fn a_failed_measure_alone_signals_its_error() {
    let refused =
        RepositoryError::Backend("permission denied for table analytic_protocol_tvl".into());
    let (mut worker, _, heartbeat) = measuring(Ok(PROGRESS), None, Err(refused));

    assert!(worker.run_cycle(at(12, 30)).await.is_ok());

    assert_eq!(signals(&heartbeat).len(), 1);
    assert!(
        signals(&heartbeat)[0].starts_with("failure: TVL measure failed:")
            && signals(&heartbeat)[0].contains("permission denied for table analytic_protocol_tvl"),
        "{:?}",
        signals(&heartbeat)
    );
}

/// Against an hour already measured taken for a failure: eleven cycles an hour would alarm.
#[tokio::test]
async fn an_hour_already_measured_signals_success() {
    let (mut worker, _, heartbeat) = measuring(Ok(PROGRESS), None, Ok(TvlMeasure::AlreadyMeasured));

    worker.run_cycle(at(12, 30)).await.unwrap();

    assert_eq!(signals(&heartbeat), ["success"]);
}

/// The worker with `locked` as the repository's answer to every locked reading.
fn reading(locked: RepositoryResult<LockedReading>) -> Scripted {
    let scripted = worker(Ok(PROGRESS), None);
    *scripted.1.locked.lock().unwrap() = locked;
    scripted
}

/// An hour long closed, left unread by an earlier cycle.
fn unread_at_nine(without_tvl: bool) -> Option<UnreadHour> {
    Some(UnreadHour {
        hour: at(9, 0),
        without_tvl,
    })
}

/// Against the reading of another hour than the measure's: it would complete a TVL it was not
/// read with.
#[tokio::test]
async fn the_locked_reading_follows_the_measure_of_its_hour() {
    let (mut worker, repository, _) = reading(Ok(LockedReading::Written));

    worker.run_cycle(at(12, 30)).await.unwrap();

    let (hour, _) = repository.measures.lock().unwrap()[0];
    assert_eq!(*repository.readings.lock().unwrap(), [hour]);
}

/// Against a failed reading signalled: under load, every cycle of the hour would alarm for a
/// reading the next one may still write.
#[tokio::test]
async fn a_failed_locked_reading_alone_signals_success() {
    let refused = RepositoryError::Timeout("canceling statement due to statement timeout".into());
    let (mut worker, _, heartbeat) = reading(Err(refused));

    worker.run_cycle(at(12, 30)).await.unwrap();

    assert_eq!(signals(&heartbeat), ["success"]);
    assert!(worker.unread_hour.is_some_and(|unread| !unread.without_tvl));
}

/// Against a reading written or found written that leaves its hour unread: the next hour would
/// signal a loss that did not happen.
#[tokio::test]
async fn a_reading_written_or_found_leaves_no_hour_unread() {
    for locked in [LockedReading::Written, LockedReading::AlreadyWritten] {
        let (mut worker, _, _) = reading(Ok(locked));
        worker.unread_hour = Some(UnreadHour {
            hour: last_closed_hour(Utc::now()),
            without_tvl: false,
        });

        worker.run_cycle(at(12, 30)).await.unwrap();

        assert!(worker.unread_hour.is_none(), "{locked:?}");
    }
}

/// Against an hour without a TVL taken for a reading that failed: the loss would not say the
/// hour lost its TVL too.
#[tokio::test]
async fn an_hour_without_its_tvl_stays_unread_as_such() {
    let (mut worker, _, heartbeat) = reading(Ok(LockedReading::WithoutTvl));

    worker.run_cycle(at(12, 30)).await.unwrap();

    assert_eq!(signals(&heartbeat), ["success"]);
    assert!(worker.unread_hour.is_some_and(|unread| unread.without_tvl));
}

/// Against the loss signalled at every cycle after it, or never forgotten: the check would stay
/// down for an hour already lost.
#[tokio::test]
async fn an_hour_left_unread_signals_its_loss_once() {
    let (mut worker, _, heartbeat) = reading(Ok(LockedReading::Written));
    worker.unread_hour = unread_at_nine(false);

    worker.run_cycle(at(12, 30)).await.unwrap();
    worker.run_cycle(at(12, 35)).await.unwrap();

    assert_eq!(
        signals(&heartbeat),
        [
            "failure: locked reading lost: 2026-01-15 09:00:00 UTC",
            "success"
        ]
    );
}

/// Against a loss that drops what its hour lacked: a lost TVL would read as a lost reading.
#[tokio::test]
async fn an_hour_lost_without_its_tvl_says_so() {
    let (mut worker, _, heartbeat) = reading(Ok(LockedReading::Written));
    worker.unread_hour = unread_at_nine(true);

    worker.run_cycle(at(12, 30)).await.unwrap();

    assert_eq!(
        signals(&heartbeat),
        ["failure: locked reading lost: 2026-01-15 09:00:00 UTC had no TVL"]
    );
}

/// Against the loss signalled after the cycle's failure: signalled once, it would never reach
/// the alarm while the cycle fails.
#[tokio::test]
async fn a_loss_is_signalled_before_a_failed_cycle() {
    let refused = RepositoryError::Backend("permission denied for table analytic_hours".into());
    let (mut worker, _, heartbeat) = worker(Ok(PROGRESS), Some(refused));
    worker.unread_hour = unread_at_nine(false);

    assert!(worker.run_cycle(at(12, 30)).await.is_err());

    assert_eq!(
        signals(&heartbeat),
        ["failure: locked reading lost: 2026-01-15 09:00:00 UTC"]
    );
}
