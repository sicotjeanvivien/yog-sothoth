use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use yog_core::domain::{FrozenHours, WrittenTranches};

/// A day of the month of the frozen hours of [`make_frozen_hours`].
pub(crate) fn at_october(day: u32, hour: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 10, day, hour, 0, 0).unwrap()
}

/// Facts from the 13th at 13:00 through the 20th at 12:00: 24h and 7d are covered, 30d is not.
pub(crate) fn make_frozen_hours() -> FrozenHours {
    FrozenHours {
        first: at_october(13, 13),
        last_frozen: at_october(20, 12),
    }
}

/// Tranches begun `minutes_ago` before their last, at 20 October 12:40: under an hour is not covered.
pub(crate) fn tranches_begun(minutes_ago: i64) -> WrittenTranches {
    let through = at_october(20, 12) + TimeDelta::minutes(40);
    WrittenTranches {
        first: through - TimeDelta::minutes(minutes_ago),
        through,
    }
}
