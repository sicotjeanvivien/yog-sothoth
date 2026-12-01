use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2SplitPositionState;

use crate::http::dto::schema::U128String;

/// A position after the split.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MeteoraDammV2SplitStateResponse {
    #[schema(value_type = U128String)]
    unlocked_liquidity: String,
    #[schema(value_type = U128String)]
    permanent_locked_liquidity: String,
    #[schema(value_type = U128String)]
    vested_liquidity: String,
    #[schema(value_type = U128String)]
    fee_a: String,
    #[schema(value_type = U128String)]
    fee_b: String,
    #[schema(value_type = U128String)]
    reward_0: String,
    #[schema(value_type = U128String)]
    reward_1: String,
}

impl From<MeteoraDammV2SplitPositionState> for MeteoraDammV2SplitStateResponse {
    fn from(s: MeteoraDammV2SplitPositionState) -> Self {
        Self {
            unlocked_liquidity: s.unlocked_liquidity.to_string(),
            permanent_locked_liquidity: s.permanent_locked_liquidity.to_string(),
            vested_liquidity: s.vested_liquidity.to_string(),
            fee_a: s.fee_a.to_string(),
            fee_b: s.fee_b.to_string(),
            reward_0: s.reward_0.to_string(),
            reward_1: s.reward_1.to_string(),
        }
    }
}
