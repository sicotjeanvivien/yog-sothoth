use serde::Serialize;
use utoipa::ToSchema;

use crate::http::dto::schema::Count;

/// The protocols' pools created over a window, summed.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PoolCreationsTotalResponse {
    #[schema(value_type = Count)]
    pools: i64,
}

impl PoolCreationsTotalResponse {
    pub(super) fn new(pools: i64) -> Self {
        Self { pools }
    }
}
