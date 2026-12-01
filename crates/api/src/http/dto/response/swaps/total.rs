use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::SwapActivityTotal;

use super::activity::SwapActivityResponse;
use crate::http::dto::schema::Count;

/// The protocols of a read summed; each field unknown as soon as one protocol's is.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SwapTotalResponse {
    #[serde(flatten)]
    activity: SwapActivityResponse,
    #[schema(value_type = Option<Count>)]
    pools: Option<i64>,
}

impl From<SwapActivityTotal> for SwapTotalResponse {
    fn from(total: SwapActivityTotal) -> Self {
        Self {
            activity: total.activity.into(),
            pools: total.pools,
        }
    }
}
