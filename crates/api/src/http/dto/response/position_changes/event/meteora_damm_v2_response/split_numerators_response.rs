use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2SplitNumerators;

/// The numerators of the shares a split moved.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MeteoraDammV2SplitNumeratorsResponse {
    unlocked_liquidity: u32,
    permanent_locked_liquidity: u32,
    fee_a: u32,
    fee_b: u32,
    reward_0: u32,
    reward_1: u32,
    inner_vesting_liquidity: u32,
}

impl From<MeteoraDammV2SplitNumerators> for MeteoraDammV2SplitNumeratorsResponse {
    fn from(n: MeteoraDammV2SplitNumerators) -> Self {
        Self {
            unlocked_liquidity: n.unlocked_liquidity,
            permanent_locked_liquidity: n.permanent_locked_liquidity,
            fee_a: n.fee_a,
            fee_b: n.fee_b,
            reward_0: n.reward_0,
            reward_1: n.reward_1,
            inner_vesting_liquidity: n.inner_vesting_liquidity,
        }
    }
}
