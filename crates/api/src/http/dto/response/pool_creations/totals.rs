use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{ProtocolPoolCreations, Window};

use super::total::PoolCreationsTotalResponse;
use crate::application::{Measured, PeriodBounds};
#[cfg(doc)]
use crate::http::dto::response::WindowedResponse;
use crate::http::dto::response::windows::{WindowPeriodResponse, WindowResponse};

/// [`WindowedResponse`] of the pools created, with their `total`.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PoolCreationTotalsResponse<T> {
    window: WindowResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
    total: Option<PoolCreationsTotalResponse>,
    items: Vec<T>,
}

impl<T: From<ProtocolPoolCreations>> PoolCreationTotalsResponse<T> {
    pub(crate) fn new<P: PeriodBounds>(
        window: Window,
        measured: Measured<Vec<ProtocolPoolCreations>, P>,
    ) -> Self {
        Self {
            window: window.into(),
            period: WindowPeriodResponse::of(window, measured.period),
            total: ProtocolPoolCreations::total(&measured.items)
                .map(PoolCreationsTotalResponse::new),
            items: measured.items.into_iter().map(T::from).collect(),
        }
    }
}
