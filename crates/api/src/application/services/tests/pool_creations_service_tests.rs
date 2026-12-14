//! Unit tests for `PoolCreationsService`: the reads a period not covered never makes, and what
//! its series reads, and the cursors a page of creators refuses.

use std::sync::Arc;

use chrono::{DateTime, TimeDelta, Utc};
use yog_core::domain::{CreatorBirthsCursor, Protocol, Window};

use super::{CreatorBirthsError, PoolCreationsService};
use crate::application::services::period::{PeriodBounds, SeriesInterval};
use crate::testing::{
    MockPoolCreationsRepo, MockProtocolActivityRepo, at_october, frozen_hours_repo,
    make_frozen_hours, pk, tranches_begun,
};

/// Mutation: a slice of 6 hours read at another width — bars of a day under `interval=6h`.
#[tokio::test]
async fn a_week_is_read_in_slices_of_six_hours() {
    let repo = Arc::new(MockPoolCreationsRepo::default());
    let svc = PoolCreationsService::new(frozen_hours_repo(Some(make_frozen_hours())), repo.clone());

    svc.list_pool_creation_series(Window::Week, SeriesInterval::SixHours, None)
        .await
        .unwrap();

    assert_eq!(*repo.widths.lock().unwrap(), [chrono::TimeDelta::hours(6)]);
}

/// Mutation: a frozen guard forced either way — thirty days summed over seven, or a week never.
#[tokio::test]
async fn the_totals_are_read_only_over_a_covered_window() {
    let repo = Arc::new(MockPoolCreationsRepo::default());
    let svc = PoolCreationsService::new(frozen_hours_repo(Some(make_frozen_hours())), repo.clone());

    svc.get_pool_creation_totals(Window::Month, None)
        .await
        .unwrap();
    assert!(repo.reads.lock().unwrap().is_empty());

    svc.get_pool_creation_totals(Window::Week, None)
        .await
        .unwrap();
    assert_eq!(*repo.reads.lock().unwrap(), ["totals"]);
}

/// Mutation: the tranche guard forced either way — half an hour summed as an hour, or a covered
/// hour never read.
#[tokio::test]
async fn the_totals_of_the_hour_are_read_only_when_its_tranches_cover_it() {
    let read = async |tranches| {
        let repo = Arc::new(MockPoolCreationsRepo::default());
        let hours = Arc::new(MockProtocolActivityRepo::with_tranches(tranches));
        PoolCreationsService::new(hours, repo.clone())
            .get_pool_creation_totals(Window::Hour, None)
            .await
            .unwrap();
        repo.reads.lock().unwrap().clone()
    };

    assert!(read(tranches_begun(30)).await.is_empty());
    assert_eq!(read(tranches_begun(120)).await, ["totals_in_tranches"]);
}

/// Mutation: an `interval` read at another step — `5m` or `1h` read as other buckets.
#[tokio::test]
async fn a_series_reads_the_buckets_of_its_interval() {
    let repo = Arc::new(MockPoolCreationsRepo::default());
    let hours = Arc::new(MockProtocolActivityRepo::with_hours_and_tranches(
        make_frozen_hours(),
        tranches_begun(120),
    ));
    let svc = PoolCreationsService::new(hours, repo.clone());

    for (window, interval) in [
        (Window::Hour, SeriesInterval::FiveMinutes),
        (Window::Week, SeriesInterval::Hour),
        (Window::Week, SeriesInterval::Day),
    ] {
        svc.list_pool_creation_series(window, interval, None)
            .await
            .unwrap();
    }

    assert_eq!(
        *repo.reads.lock().unwrap(),
        ["tranches", "hourly", "buckets"]
    );
}

fn creators_cursor(window: Window, as_of: DateTime<Utc>) -> CreatorBirthsCursor {
    CreatorBirthsCursor {
        protocol: Protocol::MeteoraDammV2,
        window,
        as_of,
        pools: 3,
        creator: pk(1),
    }
}

/// Mutation: the cursor's end or its step not compared, or the page read over the latest end — a
/// page follows one read two freezes back, ahead, mid-hour, or skips an hour; or a window not
/// covered read.
#[tokio::test]
async fn a_page_of_creators_is_read_over_its_cursors_end_within_the_margin() {
    let repo = Arc::new(MockPoolCreationsRepo::default());
    let svc = PoolCreationsService::new(frozen_hours_repo(Some(make_frozen_hours())), repo.clone());
    let read = |window, at: Option<DateTime<Utc>>| {
        svc.list_creator_births(
            window,
            Protocol::MeteoraDammV2,
            at.map(|at| creators_cursor(window, at)),
            5,
        )
    };

    let month = read(Window::Month, None).await.unwrap();
    let stale = read(Window::Day, Some(at_october(20, 11))).await;
    let ahead = read(Window::Day, Some(at_october(20, 14))).await;
    let off_step = read(
        Window::Day,
        Some(at_october(20, 13) - TimeDelta::minutes(30)),
    )
    .await;
    let behind = read(Window::Day, Some(at_october(20, 12))).await;
    let current = read(Window::Day, Some(at_october(20, 13))).await;

    assert!(month.items.items.is_empty());
    assert!(matches!(stale, Err(CreatorBirthsError::CursorRefused)));
    assert!(matches!(ahead, Err(CreatorBirthsError::CursorRefused)));
    assert!(matches!(off_step, Err(CreatorBirthsError::CursorRefused)));
    assert_eq!(behind.unwrap().period.unwrap().as_of(), at_october(20, 12));
    assert_eq!(current.unwrap().period.unwrap().as_of(), at_october(20, 13));
    assert_eq!(*repo.reads.lock().unwrap(), ["by_creator", "by_creator"]);
}

/// Mutation: the last hour's creators read on the frozen hours, or its cursor compared on the
/// hour's step — a page five minutes behind refused.
#[tokio::test]
async fn the_last_hours_creators_are_read_on_its_tranches() {
    let tranches = tranches_begun(120);
    let repo = Arc::new(MockPoolCreationsRepo::default());
    let hours = Arc::new(MockProtocolActivityRepo::with_tranches(tranches));
    let svc = PoolCreationsService::new(hours, repo.clone());
    let read = |at: Option<DateTime<Utc>>| {
        svc.list_creator_births(
            Window::Hour,
            Protocol::MeteoraDammV2,
            at.map(|at| creators_cursor(Window::Hour, at)),
            5,
        )
    };
    let minutes = TimeDelta::minutes;

    let first = read(None).await.unwrap();
    let moved = read(Some(tranches.through - minutes(5))).await;
    let stale = read(Some(tranches.through - minutes(65))).await;
    let off_step = read(Some(tranches.through - minutes(2))).await;

    assert_eq!(first.period.unwrap().as_of(), tranches.through);
    assert_eq!(
        moved.unwrap().period.unwrap().as_of(),
        tranches.through - minutes(5)
    );
    assert!(matches!(stale, Err(CreatorBirthsError::CursorRefused)));
    assert!(matches!(off_step, Err(CreatorBirthsError::CursorRefused)));
    assert_eq!(
        *repo.reads.lock().unwrap(),
        ["by_creator_in_tranches", "by_creator_in_tranches"]
    );
}
