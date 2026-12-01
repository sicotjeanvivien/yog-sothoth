use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

use crate::application::{Measured, PeriodBounds, SeriesInterval};
#[cfg(doc)]
use crate::http::dto::response::SeriesResponse;
use crate::http::dto::response::interval::IntervalResponse;
use crate::http::dto::response::windows::{WindowPeriodResponse, WindowResponse};

/// [`SeriesResponse`] of the volume the runs split, which says since when they split it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RunSplitSeriesResponse<T> {
    window: WindowResponse,
    interval: IntervalResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
    /// The first instant the runs split a bar from; `null` before they are measured.
    split_since: Option<DateTime<Utc>>,
    items: Vec<T>,
}

impl<T> RunSplitSeriesResponse<T> {
    pub(crate) fn new<U, P: PeriodBounds>(
        window: Window,
        interval: SeriesInterval,
        measured: Measured<Vec<U>, P>,
        split_since: Option<DateTime<Utc>>,
    ) -> Self
    where
        T: From<U>,
    {
        Self {
            window: window.into(),
            interval: interval.into(),
            period: WindowPeriodResponse::of(window, measured.period),
            split_since,
            items: measured.items.into_iter().map(T::from).collect(),
        }
    }
}
