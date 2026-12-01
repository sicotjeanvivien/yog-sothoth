use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{ProtocolTvlChange, Window};

use super::total::TvlTotalResponse;
use crate::application::{Measured, PeriodBounds};
#[cfg(doc)]
use crate::http::dto::response::WindowedResponse;
use crate::http::dto::response::windows::{WindowPeriodResponse, WindowResponse};

/// [`WindowedResponse`] of the TVL's change, with its `total`.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TvlTotalsResponse<T> {
    window: WindowResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
    total: Option<TvlTotalResponse>,
    items: Vec<T>,
}

impl<T: From<ProtocolTvlChange>> TvlTotalsResponse<T> {
    pub(crate) fn new<P: PeriodBounds>(
        window: Window,
        measured: Measured<Vec<ProtocolTvlChange>, P>,
    ) -> Self {
        Self {
            window: window.into(),
            period: WindowPeriodResponse::of(window, measured.period),
            total: ProtocolTvlChange::total(&measured.items).map(Into::into),
            items: measured.items.into_iter().map(T::from).collect(),
        }
    }
}
