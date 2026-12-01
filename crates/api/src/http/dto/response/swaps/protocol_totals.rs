use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{ProtocolSwapActivity, Window};

use super::previous_volume::PreviousVolumeResponse;
use super::total::SwapTotalResponse;
#[cfg(doc)]
use super::totals::SwapTotalsResponse;
use crate::application::SwapTotals;
use crate::http::dto::response::coverage_unit::CoverageUnitResponse;
use crate::http::dto::response::windows::{WindowPeriodResponse, WindowResponse};

/// [`SwapTotalsResponse`] of the protocols: their `total`, and the window before it; `previous` is
/// `null` for a read moved back by `offset`, and before any fact.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtocolSwapTotalsResponse<T> {
    window: WindowResponse,
    coverage_unit: CoverageUnitResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
    total: Option<SwapTotalResponse>,
    previous: Option<PreviousVolumeResponse>,
    items: Vec<T>,
}

impl<T: From<ProtocolSwapActivity>> ProtocolSwapTotalsResponse<T> {
    pub(crate) fn new(window: Window, offset: Option<Window>, totals: SwapTotals) -> Self {
        let measured = totals.measured;
        Self {
            window: window.into(),
            coverage_unit: window.into(),
            period: WindowPeriodResponse::moved(window, offset, measured.period),
            total: ProtocolSwapActivity::total(&measured.items).map(Into::into),
            previous: totals.previous.map(Into::into),
            items: measured.items.into_iter().map(T::from).collect(),
        }
    }
}
