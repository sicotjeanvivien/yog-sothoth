use serde::Deserialize;
use utoipa::IntoParams;

use super::events_window::EventsWindow;
use crate::http::dto::request::default_limit;
use crate::http::dto::request::window_param::WindowParam;

/// A window, ending at the first page, and forward-only cursor pagination.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields, bound = "W: EventsWindow")]
pub(crate) struct EventsParams<W: EventsWindow = WindowParam> {
    #[serde(default)]
    #[param(inline)]
    pub(super) window: W,
    #[param(min_length = 1)]
    pub(super) cursor: Option<String>,
    #[serde(default = "default_limit")]
    #[param(value_type = u8, minimum = 1, maximum = 200)]
    pub(super) limit: i64,
}
