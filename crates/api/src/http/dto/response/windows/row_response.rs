use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

use super::window_period_response::WindowPeriodResponse;
use super::window_response::WindowResponse;
use crate::application::PeriodBounds;

/// The windows the service reads, each with what it says of its period.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct WindowRowResponse {
    window: WindowResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
}

impl<P: PeriodBounds> From<(Window, Option<P>)> for WindowRowResponse {
    fn from((window, period): (Window, Option<P>)) -> Self {
        Self {
            window: window.into(),
            period: WindowPeriodResponse::of(window, period),
        }
    }
}
