use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2UpdateRewardDurationEvent;

use crate::http::dto::schema::U128String;

/// A reward's funding window changed, in seconds.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::reward_changes) struct MeteoraDammV2RewardDurationChangeResponse
{
    reward_index: u8,
    #[schema(value_type = U128String)]
    old_reward_duration: String,
    #[schema(value_type = U128String)]
    new_reward_duration: String,
}

impl From<MeteoraDammV2UpdateRewardDurationEvent> for MeteoraDammV2RewardDurationChangeResponse {
    fn from(e: MeteoraDammV2UpdateRewardDurationEvent) -> Self {
        Self {
            reward_index: e.reward_index,
            old_reward_duration: e.old_reward_duration.to_string(),
            new_reward_duration: e.new_reward_duration.to_string(),
        }
    }
}
