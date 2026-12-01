use serde::Deserialize;
use utoipa::IntoParams;

use super::kind_param::KindParam;
use super::sort_param::SortParam;
use crate::http::dto::request::default_limit;
use crate::http::dto::request::measure_window_param::MeasureWindowParam;

/// A window, the kind kept, the order, and forward-only cursor pagination.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
pub(crate) struct LiquidityMovesParams {
    #[serde(default)]
    #[param(inline)]
    pub(super) window: MeasureWindowParam,
    #[param(inline, nullable = false)]
    pub(super) kind: Option<KindParam>,
    #[serde(default)]
    #[param(inline)]
    pub(super) sort: SortParam,
    #[param(min_length = 1)]
    pub(super) cursor: Option<String>,
    #[serde(default = "default_limit")]
    #[param(value_type = u8, minimum = 1, maximum = 200)]
    pub(super) limit: i64,
}
