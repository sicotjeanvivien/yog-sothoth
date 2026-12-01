use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2UpdateRewardFunderEvent;

/// A reward's funder changed.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::reward_changes) struct MeteoraDammV2RewardFunderChangeResponse {
    reward_index: u8,
    #[schema(min_length = 1)]
    old_funder: String,
    #[schema(min_length = 1)]
    new_funder: String,
}

impl From<MeteoraDammV2UpdateRewardFunderEvent> for MeteoraDammV2RewardFunderChangeResponse {
    fn from(e: MeteoraDammV2UpdateRewardFunderEvent) -> Self {
        Self {
            reward_index: e.reward_index,
            old_funder: e.old_funder.to_string(),
            new_funder: e.new_funder.to_string(),
        }
    }
}
