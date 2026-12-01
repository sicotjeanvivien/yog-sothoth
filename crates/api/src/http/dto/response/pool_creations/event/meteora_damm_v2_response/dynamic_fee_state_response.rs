use serde::Serialize;
use utoipa::ToSchema;

use super::dynamic_fee_response::MeteoraDammV2DynamicFeeResponse;

/// Whether the pool is created with a dynamic fee.
#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(super) enum MeteoraDammV2DynamicFeeStateResponse {
    Off,
    On(MeteoraDammV2DynamicFeeResponse),
}
