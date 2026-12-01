use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2InitializeRewardEvent;

use crate::http::dto::schema::U128String;

/// A reward set up on its pool: its mint, who funds it, who created it, its rank and the length
/// of a funding window, in seconds.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::reward_changes) struct MeteoraDammV2RewardInitializeResponse {
    #[schema(min_length = 1)]
    reward_mint: String,
    #[schema(min_length = 1)]
    funder: String,
    #[schema(min_length = 1)]
    creator: String,
    reward_index: u8,
    #[schema(value_type = U128String)]
    reward_duration: String,
}

impl From<MeteoraDammV2InitializeRewardEvent> for MeteoraDammV2RewardInitializeResponse {
    fn from(e: MeteoraDammV2InitializeRewardEvent) -> Self {
        Self {
            reward_mint: e.reward_mint.to_string(),
            funder: e.funder.to_string(),
            creator: e.creator.to_string(),
            reward_index: e.reward_index,
            reward_duration: e.reward_duration.to_string(),
        }
    }
}
