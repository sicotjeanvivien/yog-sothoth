mod bps_change_response;
mod dynamic_fee_change_response;
mod fee_changes_response;
mod numerator_change_response;
mod pool_fees_response;
mod pool_status_response;

use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2PoolChange;

use pool_fees_response::MeteoraDammV2PoolFeesResponse;
use pool_status_response::MeteoraDammV2PoolStatusResponse;

/// What a DAMM v2 pool change is, named by `kind`, and what that change says.
#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(super) enum PoolChangeEventMeteoraDammV2Response {
    Status(MeteoraDammV2PoolStatusResponse),
    Fees(MeteoraDammV2PoolFeesResponse),
}

impl From<MeteoraDammV2PoolChange> for PoolChangeEventMeteoraDammV2Response {
    fn from(change: MeteoraDammV2PoolChange) -> Self {
        match change {
            MeteoraDammV2PoolChange::Status(e) => Self::Status(e.into()),
            MeteoraDammV2PoolChange::Fees(e) => Self::Fees(e.into()),
        }
    }
}
