use chrono::{DateTime, Utc};
use yog_core::domain::{FrozenPeriod, Protocol};

pub(super) type PeriodRead = (&'static str, FrozenPeriod, Option<Protocol>);
pub(super) type InstantRead = (&'static str, DateTime<Utc>, Option<Protocol>);
