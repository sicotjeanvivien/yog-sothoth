use serde::Deserialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

use crate::http::dto::request::list_events::EventsWindow;

#[derive(Debug, Default, Deserialize, Clone, Copy, ToSchema)]
pub(crate) enum WindowParam {
    #[default]
    #[serde(rename = "24h")]
    Day,
    #[serde(rename = "7d")]
    Week,
    #[serde(rename = "30d")]
    Month,
}

impl From<WindowParam> for Window {
    fn from(value: WindowParam) -> Self {
        match value {
            WindowParam::Day => Window::Day,
            WindowParam::Week => Window::Week,
            WindowParam::Month => Window::Month,
        }
    }
}

impl EventsWindow for WindowParam {
    const LONGEST: Window = Window::Month;
}
