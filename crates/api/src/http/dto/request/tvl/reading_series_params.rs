mod reading_interval_param;

use serde::Deserialize;
use utoipa::IntoParams;

use crate::http::dto::request::window_param::WindowParam;

use reading_interval_param::ReadingIntervalParam;

/// The readings over `window`, one per `interval`.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReadingSeriesParams {
    #[serde(default)]
    #[param(inline)]
    pub(crate) window: WindowParam,
    #[param(inline, nullable = false)]
    pub(crate) interval: Option<ReadingIntervalParam>,
}
