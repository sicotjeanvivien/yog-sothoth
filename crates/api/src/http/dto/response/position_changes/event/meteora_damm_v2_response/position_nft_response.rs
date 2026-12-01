use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{MeteoraDammV2ClosePositionEvent, MeteoraDammV2CreatePositionEvent};

/// The position opened or closed, its owner, and the mint of the NFT that holds it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::position_changes::event) struct MeteoraDammV2PositionNftResponse
{
    #[schema(min_length = 1)]
    position: String,
    #[schema(min_length = 1)]
    owner: String,
    #[schema(min_length = 1)]
    position_nft_mint: String,
}

impl From<MeteoraDammV2CreatePositionEvent> for MeteoraDammV2PositionNftResponse {
    fn from(e: MeteoraDammV2CreatePositionEvent) -> Self {
        Self {
            position: e.position.to_string(),
            owner: e.owner.to_string(),
            position_nft_mint: e.position_nft_mint.to_string(),
        }
    }
}

impl From<MeteoraDammV2ClosePositionEvent> for MeteoraDammV2PositionNftResponse {
    fn from(e: MeteoraDammV2ClosePositionEvent) -> Self {
        Self {
            position: e.position.to_string(),
            owner: e.owner.to_string(),
            position_nft_mint: e.position_nft_mint.to_string(),
        }
    }
}
