use serde::Serialize;
use utoipa::ToSchema;
use yog_core::application::decode_meteora_damm_v2_pool_fees_update;
use yog_core::domain::MeteoraDammV2UpdatePoolFeesEvent;

use super::fee_changes_response::MeteoraDammV2FeeChangesResponse;

/// The pool's fees updated by its operator, and what changed: `null` when the bytes do not decode.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::pool_changes) struct MeteoraDammV2PoolFeesResponse {
    #[schema(min_length = 1)]
    operator: String,
    fees: Option<MeteoraDammV2FeeChangesResponse>,
}

impl From<MeteoraDammV2UpdatePoolFeesEvent> for MeteoraDammV2PoolFeesResponse {
    fn from(e: MeteoraDammV2UpdatePoolFeesEvent) -> Self {
        Self {
            operator: e.operator.to_string(),
            fees: decode_meteora_damm_v2_pool_fees_update(&e.params_raw)
                .ok()
                .map(Into::into),
        }
    }
}
