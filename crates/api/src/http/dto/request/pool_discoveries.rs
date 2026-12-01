use serde::Deserialize;
use utoipa::IntoParams;

use crate::http::dto::request::window_param::WindowParam;

/// A measure over a window ending at the last frozen hour; 24 hours by default.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
pub(crate) struct WindowParams {
    #[serde(default)]
    #[param(inline)]
    pub(crate) window: WindowParam,
}
