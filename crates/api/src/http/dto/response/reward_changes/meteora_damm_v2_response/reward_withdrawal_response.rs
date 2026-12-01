use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{
    MeteoraDammV2WithdrawDeadLiquidityRewardEvent, MeteoraDammV2WithdrawIneligibleRewardEvent,
};

use crate::http::dto::schema::U128String;

/// A reward amount withdrawn from the pool: the mint and what left.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::reward_changes) struct MeteoraDammV2RewardWithdrawalResponse {
    #[schema(min_length = 1)]
    reward_mint: String,
    #[schema(value_type = U128String)]
    amount: String,
}

impl From<MeteoraDammV2WithdrawIneligibleRewardEvent> for MeteoraDammV2RewardWithdrawalResponse {
    fn from(e: MeteoraDammV2WithdrawIneligibleRewardEvent) -> Self {
        Self {
            reward_mint: e.reward_mint.to_string(),
            amount: e.amount.to_string(),
        }
    }
}

impl From<MeteoraDammV2WithdrawDeadLiquidityRewardEvent> for MeteoraDammV2RewardWithdrawalResponse {
    fn from(e: MeteoraDammV2WithdrawDeadLiquidityRewardEvent) -> Self {
        Self {
            reward_mint: e.reward_mint.to_string(),
            amount: e.amount.to_string(),
        }
    }
}
