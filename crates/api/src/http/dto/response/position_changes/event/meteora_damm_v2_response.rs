mod permanent_lock_response;
mod position_nft_response;
mod split_amounts_response;
mod split_numerators_response;
mod split_response;
mod split_state_response;
mod vesting_lock_response;

use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2PositionChange;

use permanent_lock_response::MeteoraDammV2PermanentLockResponse;
use position_nft_response::MeteoraDammV2PositionNftResponse;
use split_response::MeteoraDammV2SplitResponse;
use vesting_lock_response::MeteoraDammV2VestingLockResponse;

/// What a DAMM v2 position change is, named by `kind`, and what that change says.
#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(super) enum PositionChangeEventMeteoraDammV2Response {
    Open(MeteoraDammV2PositionNftResponse),
    Close(MeteoraDammV2PositionNftResponse),
    VestingLock(MeteoraDammV2VestingLockResponse),
    PermanentLock(MeteoraDammV2PermanentLockResponse),
    Split(Box<MeteoraDammV2SplitResponse>),
}

impl From<MeteoraDammV2PositionChange> for PositionChangeEventMeteoraDammV2Response {
    fn from(change: MeteoraDammV2PositionChange) -> Self {
        match change {
            MeteoraDammV2PositionChange::Open(e) => Self::Open(e.into()),
            MeteoraDammV2PositionChange::Close(e) => Self::Close(e.into()),
            MeteoraDammV2PositionChange::VestingLock(e) => Self::VestingLock(e.into()),
            MeteoraDammV2PositionChange::PermanentLock(e) => Self::PermanentLock(e.into()),
            MeteoraDammV2PositionChange::Split(e) => Self::Split(Box::new((*e).into())),
        }
    }
}
