mod row_response;
mod window_period_response;
mod window_response;

use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

use crate::application::PeriodBounds;

use row_response::WindowRowResponse;
pub(in crate::http::dto::response) use window_period_response::WindowPeriodResponse;
pub(in crate::http::dto::response) use window_response::WindowResponse;

/// Every window, the shortest first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WindowsResponse {
    items: Vec<WindowRowResponse>,
}

impl WindowsResponse {
    pub(crate) fn new<P: PeriodBounds>(windows: Vec<(Window, Option<P>)>) -> Self {
        Self {
            items: windows.into_iter().map(Into::into).collect(),
        }
    }
}
