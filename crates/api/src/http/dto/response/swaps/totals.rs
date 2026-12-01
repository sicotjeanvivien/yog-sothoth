use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

use crate::application::{Measured, PeriodBounds};
use crate::http::dto::response::coverage_unit::CoverageUnitResponse;
use crate::http::dto::response::windows::{WindowPeriodResponse, WindowResponse};

/// The swaps over `from..asOf`: `coverageUnit` is what their coverage counts.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SwapTotalsResponse<T> {
    window: WindowResponse,
    coverage_unit: CoverageUnitResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
    items: Vec<T>,
}

impl<T> SwapTotalsResponse<T> {
    pub(crate) fn new<U, P: PeriodBounds>(
        window: Window,
        offset: Option<Window>,
        measured: Measured<Vec<U>, P>,
    ) -> Self
    where
        T: From<U>,
    {
        Self {
            window: window.into(),
            coverage_unit: window.into(),
            period: WindowPeriodResponse::moved(window, offset, measured.period),
            items: measured.items.into_iter().map(T::from).collect(),
        }
    }
}
