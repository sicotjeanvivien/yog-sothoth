//! Unit tests for `PositionFirstDepositsService`: the deposits' own coverage, and what each read
//! takes over a covered window.

use std::sync::Arc;

use chrono::TimeDelta;
use yog_core::domain::{Protocol, Window, WrittenTranches};

use super::PositionFirstDepositsService;
use crate::application::services::period::{PeriodBounds, SeriesInterval};
use crate::testing::{
    MockPositionFirstDepositsRepo, MockProtocolActivityRepo, at_october, frozen_hours_repo,
    make_frozen_hours,
};

fn service(repo: &Arc<MockPositionFirstDepositsRepo>) -> PositionFirstDepositsService {
    PositionFirstDepositsService::new(frozen_hours_repo(Some(make_frozen_hours())), repo.clone())
}

fn measured_from(since: chrono::DateTime<chrono::Utc>) -> Arc<MockPositionFirstDepositsRepo> {
    Arc::new(MockPositionFirstDepositsRepo {
        since: Some(since),
        ..MockPositionFirstDepositsRepo::default()
    })
}

fn reads(repo: &MockPositionFirstDepositsRepo) -> Vec<&'static str> {
    repo.reads.lock().unwrap().clone()
}

/// Mutation: the coverage taken from the facts — a window the deposits start inside read as
/// whole; or deposits never written covered from the facts' first hour.
#[tokio::test]
async fn no_row_while_the_deposits_do_not_cover_the_window() {
    let late = measured_from(at_october(20, 0) + TimeDelta::minutes(5));
    let unmeasured = Arc::new(MockPositionFirstDepositsRepo::default());

    let day = service(&late)
        .get_totals(Window::Day, Protocol::MeteoraDammV2)
        .await
        .unwrap();
    let not_yet = service(&unmeasured)
        .get_totals(Window::Day, Protocol::MeteoraDammV2)
        .await
        .unwrap();

    assert_eq!(day.period.unwrap().covered_since(), at_october(20, 1));
    assert!(day.items.is_empty() && reads(&late).is_empty());
    assert_eq!(
        not_yet.period.unwrap().covered_since(),
        not_yet.period.unwrap().as_of()
    );
    assert!(not_yet.items.is_empty() && reads(&unmeasured).is_empty());
}

/// Mutation: the guard forced shut — a covered window never read.
#[tokio::test]
async fn a_covered_window_reads_its_totals() {
    let repo = measured_from(at_october(13, 13));

    let totals = service(&repo)
        .get_totals(Window::Day, Protocol::MeteoraDammV2)
        .await
        .unwrap();

    assert_eq!(totals.items.len(), 1);
    assert_eq!(reads(&repo), ["totals"]);
}

/// Mutation: a series read at another step, or the last hour read from the frozen hours.
#[tokio::test]
async fn a_series_reads_the_deposits_at_its_interval() {
    let repo = measured_from(at_october(13, 13));
    let hours = MockProtocolActivityRepo::with_hours_and_tranches(
        make_frozen_hours(),
        WrittenTranches {
            first: at_october(13, 13),
            through: at_october(20, 12) + TimeDelta::minutes(40),
        },
    );
    let svc = PositionFirstDepositsService::new(Arc::new(hours), repo.clone());

    for (window, interval) in [
        (Window::Day, SeriesInterval::Hour),
        (Window::Week, SeriesInterval::SixHours),
        (Window::Hour, SeriesInterval::FiveMinutes),
    ] {
        svc.list_series(window, interval, Protocol::MeteoraDammV2)
            .await
            .unwrap();
    }

    assert_eq!(reads(&repo), ["hourly", "buckets", "tranches"]);
    assert_eq!(*repo.widths.lock().unwrap(), [TimeDelta::hours(6)]);
}

/// Mutation: the series judged on the deposits' coverage — bars served under `open: false`.
#[tokio::test]
async fn a_series_keeps_its_coverage_and_opens_on_the_facts() {
    let repo = measured_from(at_october(20, 0));

    let series = service(&repo)
        .list_series(Window::Day, SeriesInterval::Hour, Protocol::MeteoraDammV2)
        .await
        .unwrap();

    let period = series.period.unwrap();
    assert_eq!(period.covered_since(), at_october(20, 0));
    assert_eq!(period.opening_since(), at_october(13, 13));
}
