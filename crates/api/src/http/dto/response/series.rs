use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

use super::interval::IntervalResponse;
use super::windows::{WindowPeriodResponse, WindowResponse};
use crate::application::{Measured, PeriodBounds, SeriesInterval};

/// A measure by bucket: `interval` is the step of the buckets `from..asOf` hold.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SeriesResponse<T> {
    window: WindowResponse,
    interval: IntervalResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
    items: Vec<T>,
}

impl<T> SeriesResponse<T> {
    pub(crate) fn new<U, P: PeriodBounds>(
        window: Window,
        interval: SeriesInterval,
        measured: Measured<Vec<U>, P>,
    ) -> Self
    where
        T: From<U>,
    {
        Self {
            window: window.into(),
            interval: interval.into(),
            period: WindowPeriodResponse::of(window, measured.period),
            items: measured.items.into_iter().map(T::from).collect(),
        }
    }
}
