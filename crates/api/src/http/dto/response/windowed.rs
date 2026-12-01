//! The envelope of a measure over a window: the window, the period it covers,
//! and the rows. ⚠️ A total whose period starts before `coveredSince` has no row.

use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

use super::windows::{WindowPeriodResponse, WindowResponse};
use crate::application::{Measured, PeriodBounds};

/// A measure over its window.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WindowedResponse<T> {
    window: WindowResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
    items: Vec<T>,
}

impl<T> WindowedResponse<T> {
    pub(crate) fn new<U, P: PeriodBounds>(window: Window, measured: Measured<Vec<U>, P>) -> Self
    where
        T: From<U>,
    {
        Self {
            window: window.into(),
            period: WindowPeriodResponse::of(window, measured.period),
            items: measured.items.into_iter().map(T::from).collect(),
        }
    }
}
