use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

/// What `poolHours` and `poolHoursValued` count: a pool's hours, or over `1h` its tranches.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response) enum CoverageUnitResponse {
    PoolHours,
    PoolTranches,
}

impl From<Window> for CoverageUnitResponse {
    fn from(window: Window) -> Self {
        match window {
            Window::Hour => Self::PoolTranches,
            Window::Day | Window::Week | Window::Month => Self::PoolHours,
        }
    }
}
