use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

use crate::application::{Measured, PeriodBounds, SeriesInterval};
use crate::http::dto::response::coverage_unit::CoverageUnitResponse;
use crate::http::dto::response::interval::IntervalResponse;
use crate::http::dto::response::windows::{WindowPeriodResponse, WindowResponse};

/// The swaps by bucket: `interval` is their step, `coverageUnit` what their coverage counts.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SwapSeriesResponse<T> {
    window: WindowResponse,
    interval: IntervalResponse,
    coverage_unit: CoverageUnitResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
    items: Vec<T>,
}

impl<T> SwapSeriesResponse<T> {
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
            coverage_unit: window.into(),
            period: WindowPeriodResponse::of(window, measured.period),
            items: measured.items.into_iter().map(T::from).collect(),
        }
    }
}
