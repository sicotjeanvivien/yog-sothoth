use serde::Deserialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

use crate::http::dto::request::list_events::EventsWindow;

#[derive(Debug, Default, Deserialize, Clone, Copy, ToSchema)]
pub(crate) enum WeekWindowParam {
    #[default]
    #[serde(rename = "24h")]
    Day,
    #[serde(rename = "7d")]
    Week,
}

impl From<WeekWindowParam> for Window {
    fn from(value: WeekWindowParam) -> Self {
        match value {
            WeekWindowParam::Day => Window::Day,
            WeekWindowParam::Week => Window::Week,
        }
    }
}

impl EventsWindow for WeekWindowParam {
    const LONGEST: Window = Window::Week;
}
