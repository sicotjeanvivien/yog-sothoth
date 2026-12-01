use serde::Deserialize;
use utoipa::IntoParams;

use crate::http::dto::request::default_limit;
use crate::http::dto::request::window_param::WindowParam;

/// A window, ending at the first page, and forward-only cursor pagination.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
pub(crate) struct TokenPricesParams {
    #[serde(default)]
    #[param(inline)]
    pub(super) window: WindowParam,
    #[param(min_length = 1)]
    pub(super) cursor: Option<String>,
    #[serde(default = "default_limit")]
    #[param(value_type = u8, minimum = 1, maximum = 200)]
    pub(super) limit: i64,
}
