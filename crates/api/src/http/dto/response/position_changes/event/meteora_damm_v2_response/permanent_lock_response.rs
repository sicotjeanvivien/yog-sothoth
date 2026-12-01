use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2PermanentLockPositionEvent;

use crate::http::dto::schema::U128String;

/// The position's liquidity locked for good, and the position's total so locked after it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::position_changes::event) struct MeteoraDammV2PermanentLockResponse
{
    #[schema(min_length = 1)]
    position: String,
    #[schema(value_type = U128String)]
    locked_liquidity: String,
    #[schema(value_type = U128String)]
    total_permanent_locked_liquidity: String,
}

impl From<MeteoraDammV2PermanentLockPositionEvent> for MeteoraDammV2PermanentLockResponse {
    fn from(e: MeteoraDammV2PermanentLockPositionEvent) -> Self {
        Self {
            position: e.position.to_string(),
            locked_liquidity: e.lock_liquidity_amount.to_string(),
            total_permanent_locked_liquidity: e.total_permanent_locked_liquidity.to_string(),
        }
    }
}
