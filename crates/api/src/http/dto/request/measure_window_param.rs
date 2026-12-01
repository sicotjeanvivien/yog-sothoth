#[cfg(doc)]
use super::window_param::WindowParam;
use serde::Deserialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

/// The window of a measure, of the moves or of the runs: [`WindowParam`]'s, and `1h`, the last hour
/// through the last tranche written, or for the TVL through the last frozen hour.
#[derive(Debug, Default, Deserialize, Clone, Copy, ToSchema)]
pub(crate) enum MeasureWindowParam {
    #[serde(rename = "1h")]
    Hour,
    #[default]
    #[serde(rename = "24h")]
    Day,
    #[serde(rename = "7d")]
    Week,
    #[serde(rename = "30d")]
    Month,
}

impl From<MeasureWindowParam> for Window {
    fn from(value: MeasureWindowParam) -> Self {
        match value {
            MeasureWindowParam::Hour => Window::Hour,
            MeasureWindowParam::Day => Window::Day,
            MeasureWindowParam::Week => Window::Week,
            MeasureWindowParam::Month => Window::Month,
        }
    }
}
