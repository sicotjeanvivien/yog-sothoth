use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2SplitAmounts;

use crate::http::dto::schema::U128String;

/// What a split moved to the second position.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MeteoraDammV2SplitAmountsResponse {
    #[schema(value_type = U128String)]
    permanent_locked_liquidity: String,
    #[schema(value_type = U128String)]
    unlocked_liquidity: String,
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

impl From<MeteoraDammV2SplitAmounts> for MeteoraDammV2SplitAmountsResponse {
    fn from(a: MeteoraDammV2SplitAmounts) -> Self {
        Self {
            permanent_locked_liquidity: a.permanent_locked_liquidity.to_string(),
            unlocked_liquidity: a.unlocked_liquidity.to_string(),
            vested_liquidity: a.vested_liquidity.to_string(),
            fee_a: a.fee_a.to_string(),
            fee_b: a.fee_b.to_string(),
            reward_0: a.reward_0.to_string(),
            reward_1: a.reward_1.to_string(),
        }
    }
}
