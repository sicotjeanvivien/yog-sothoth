mod reward_duration_change_response;
mod reward_fund_response;
mod reward_funder_change_response;
mod reward_initialize_response;
mod reward_withdrawal_response;

use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2RewardChange;

use reward_duration_change_response::MeteoraDammV2RewardDurationChangeResponse;
use reward_fund_response::MeteoraDammV2RewardFundResponse;
use reward_funder_change_response::MeteoraDammV2RewardFunderChangeResponse;
use reward_initialize_response::MeteoraDammV2RewardInitializeResponse;
use reward_withdrawal_response::MeteoraDammV2RewardWithdrawalResponse;

/// What a DAMM v2 reward change is, named by `kind`, and what that change says.
#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(super) enum RewardChangeEventMeteoraDammV2Response {
    Initialize(MeteoraDammV2RewardInitializeResponse),
    Fund(MeteoraDammV2RewardFundResponse),
    DurationChange(MeteoraDammV2RewardDurationChangeResponse),
    FunderChange(MeteoraDammV2RewardFunderChangeResponse),
    IneligibleWithdrawal(MeteoraDammV2RewardWithdrawalResponse),
    DeadLiquidityWithdrawal(MeteoraDammV2RewardWithdrawalResponse),
}

impl From<MeteoraDammV2RewardChange> for RewardChangeEventMeteoraDammV2Response {
    fn from(change: MeteoraDammV2RewardChange) -> Self {
        match change {
            MeteoraDammV2RewardChange::Initialize(e) => Self::Initialize(e.into()),
            MeteoraDammV2RewardChange::Fund(e) => Self::Fund(e.into()),
            MeteoraDammV2RewardChange::DurationChange(e) => Self::DurationChange(e.into()),
            MeteoraDammV2RewardChange::FunderChange(e) => Self::FunderChange(e.into()),
            MeteoraDammV2RewardChange::IneligibleWithdrawal(e) => {
                Self::IneligibleWithdrawal(e.into())
            }
            MeteoraDammV2RewardChange::DeadLiquidityWithdrawal(e) => {
                Self::DeadLiquidityWithdrawal(e.into())
            }
        }
    }
}
