use serde::Serialize;
use utoipa::ToSchema;

use crate::http::dto::response::pool_creations::MeteoraDammV2DynamicFeeResponse;

/// `disabled`: cp-amm reads parameters all at zero as "turn the dynamic fee off".
#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "change", rename_all = "snake_case")]
pub(super) enum MeteoraDammV2DynamicFeeChangeResponse {
    Unchanged,
    Disabled,
    Set(MeteoraDammV2DynamicFeeResponse),
}
