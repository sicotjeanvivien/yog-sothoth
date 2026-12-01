use serde::Deserialize;
use utoipa::IntoParams;

use super::status_param::StatusParam;
use crate::http::dto::request::default_limit;

/// Every announcement, or those of one status, forward-only cursor pagination.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
pub(crate) struct AnnouncementsParams {
    #[param(inline)]
    pub(super) status: Option<StatusParam>,
    #[param(min_length = 1)]
    pub(super) cursor: Option<String>,
    #[serde(default = "default_limit")]
    #[param(value_type = u8, minimum = 1, maximum = 200)]
    pub(super) limit: i64,
}
