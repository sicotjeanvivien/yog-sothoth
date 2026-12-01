use serde::Deserialize;
use utoipa::IntoParams;

use crate::http::dto::request::measure_window_param::MeasureWindowParam;
#[cfg(doc)]
use crate::http::dto::request::measure_window_params::MeasureWindowParams;

/// [`MeasureWindowParams`], moved `offset` back: the previous window is `offset=` its length.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
pub(crate) struct MeasureActivityParams {
    #[serde(default)]
    #[param(inline)]
    pub(crate) window: MeasureWindowParam,
    #[param(inline)]
    pub(crate) offset: Option<MeasureWindowParam>,
}
