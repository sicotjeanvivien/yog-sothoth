use chrono::{DateTime, Datelike, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2FundRewardEvent;

use crate::http::dto::schema::U128String;

/// A reward funded: what the funder sent and what reached the vault, the end of the funding
/// window, and the emission rate before and after, Q64.64.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::reward_changes) struct MeteoraDammV2RewardFundResponse {
    #[schema(min_length = 1)]
    funder: String,
    #[schema(min_length = 1)]
    reward_mint: String,
    reward_index: u8,
    #[schema(value_type = U128String)]
    amount: String,
    #[schema(value_type = U128String)]
    transfer_fee_excluded_amount_in: String,
    /// `null` when the chain's seconds fall past the year 9999, which RFC 3339 cannot write.
    reward_duration_end: Option<DateTime<Utc>>,
    #[schema(value_type = U128String)]
    pre_reward_rate: String,
    #[schema(value_type = U128String)]
    post_reward_rate: String,
}

impl From<MeteoraDammV2FundRewardEvent> for MeteoraDammV2RewardFundResponse {
    fn from(e: MeteoraDammV2FundRewardEvent) -> Self {
        Self {
            funder: e.funder.to_string(),
            reward_mint: e.mint_reward.to_string(),
            reward_index: e.reward_index,
            amount: e.amount.to_string(),
            transfer_fee_excluded_amount_in: e.transfer_fee_excluded_amount_in.to_string(),
            reward_duration_end: i64::try_from(e.reward_duration_end)
                .ok()
                .and_then(|seconds| DateTime::from_timestamp(seconds, 0))
                .filter(|end| end.year() <= 9999),
            pre_reward_rate: e.pre_reward_rate.to_string(),
            post_reward_rate: e.post_reward_rate.to_string(),
        }
    }
}
