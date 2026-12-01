use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

use crate::application::{Availability, PeriodBounds};

/// What a response says of its window: its bounds, whether it is open, and whether it runs late.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response) struct WindowPeriodResponse {
    /// Where the window starts, `null` before any fact.
    from: Option<DateTime<Utc>>,
    /// The instant the rows reflect.
    as_of: Option<DateTime<Utc>>,
    /// Where the read's coverage starts.
    covered_since: Option<DateTime<Utc>>,
    /// Whether the service opens this window: it is covered whole, and not held closed.
    open: bool,
    /// When it will be covered whole; `null` when open, or when no date can be said.
    opens_at: Option<DateTime<Utc>>,
    /// Whether `asOf` is further behind than a frozen hour or a tranche should be.
    late: bool,
}

impl WindowPeriodResponse {
    pub(in crate::http::dto::response) fn of<P: PeriodBounds>(
        window: Window,
        period: Option<P>,
    ) -> Self {
        Self::moved(window, None, period)
    }

    pub(in crate::http::dto::response) fn moved<P: PeriodBounds>(
        window: Window,
        offset: Option<Window>,
        period: Option<P>,
    ) -> Self {
        let availability = Availability::of(window, offset, period, Utc::now());
        Self {
            from: period.map(|s| s.from()),
            as_of: period.map(|s| s.as_of()),
            covered_since: period.map(|s| s.covered_since()),
            open: availability.open,
            opens_at: availability.opens_at,
            late: availability.late,
        }
    }
}
