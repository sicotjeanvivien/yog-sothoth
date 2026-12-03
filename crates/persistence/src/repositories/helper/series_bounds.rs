use chrono::{DateTime, TimeDelta, Utc};
use yog_core::domain::{FrozenPeriod, TranchePeriod};

/// The bounds of a series: buckets of `width` from `from` to `as_of`, none before `covered_since`.
pub(crate) struct SeriesBounds {
    pub(crate) from: DateTime<Utc>,
    pub(crate) as_of: DateTime<Utc>,
    pub(crate) covered_since: DateTime<Utc>,
    pub(crate) width: TimeDelta,
}

impl SeriesBounds {
    /// The frozen hours of `period`, by bucket of `width`.
    pub(crate) fn frozen(period: &FrozenPeriod, width: TimeDelta) -> Self {
        Self {
            from: period.from,
            as_of: period.as_of,
            covered_since: period.covered_since,
            width,
        }
    }

    /// The five-minute tranches of `period`, one bucket each.
    pub(crate) fn tranches(period: &TranchePeriod) -> Self {
        Self {
            from: period.from,
            as_of: period.as_of,
            covered_since: period.covered_since,
            width: TimeDelta::minutes(5),
        }
    }
}
