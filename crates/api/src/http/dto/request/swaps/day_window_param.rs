use serde::Deserialize;
use utoipa::ToSchema;
use yog_core::domain::Window;

use crate::http::dto::request::list_events::EventsWindow;

#[derive(Debug, Default, Deserialize, Clone, Copy, ToSchema)]
pub(crate) enum DayWindowParam {
    #[default]
    #[serde(rename = "24h")]
    Day,
}

impl From<DayWindowParam> for Window {
    fn from(value: DayWindowParam) -> Self {
        match value {
            DayWindowParam::Day => Window::Day,
        }
    }
}

impl EventsWindow for DayWindowParam {
    const LONGEST: Window = Window::Day;
}
