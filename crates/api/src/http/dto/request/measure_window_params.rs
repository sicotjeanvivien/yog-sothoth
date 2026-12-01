use serde::Deserialize;
use utoipa::IntoParams;

use super::measure_window_param::MeasureWindowParam;
#[cfg(doc)]
use super::pool_discoveries::WindowParams;

/// [`WindowParams`] with `1h`.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
pub(crate) struct MeasureWindowParams {
    #[serde(default)]
    #[param(inline)]
    pub(crate) window: MeasureWindowParam,
}
