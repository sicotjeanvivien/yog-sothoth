use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2LockPositionEvent;

use crate::http::dto::schema::U128String;

/// The position's liquidity put under a vesting: released at the cliff, then by period.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::position_changes::event) struct MeteoraDammV2VestingLockResponse
{
    #[schema(min_length = 1)]
    position: String,
    #[schema(min_length = 1)]
    owner: String,
    #[schema(min_length = 1)]
    vesting: String,
    #[schema(value_type = U128String)]
    cliff_point: String,
    #[schema(value_type = U128String)]
    period_frequency: String,
    #[schema(value_type = U128String)]
    cliff_unlock_liquidity: String,
    #[schema(value_type = U128String)]
    liquidity_per_period: String,
    number_of_period: u16,
}

impl From<MeteoraDammV2LockPositionEvent> for MeteoraDammV2VestingLockResponse {
    fn from(e: MeteoraDammV2LockPositionEvent) -> Self {
        Self {
            position: e.position.to_string(),
            owner: e.owner.to_string(),
            vesting: e.vesting.to_string(),
            cliff_point: e.cliff_point.to_string(),
            period_frequency: e.period_frequency.to_string(),
            cliff_unlock_liquidity: e.cliff_unlock_liquidity.to_string(),
            liquidity_per_period: e.liquidity_per_period.to_string(),
            number_of_period: e.number_of_period,
        }
    }
}
