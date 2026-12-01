use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2SplitPositionEvent;

use super::split_amounts_response::MeteoraDammV2SplitAmountsResponse;
use super::split_numerators_response::MeteoraDammV2SplitNumeratorsResponse;
use super::split_state_response::MeteoraDammV2SplitStateResponse;
use crate::http::dto::schema::U128String;

/// A position split in two: what moved from the first to the second, both after it, and the
/// numerators of the shares moved.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::position_changes::event) struct MeteoraDammV2SplitResponse {
    #[schema(min_length = 1)]
    first_position: String,
    #[schema(min_length = 1)]
    second_position: String,
    #[schema(min_length = 1)]
    first_owner: String,
    #[schema(min_length = 1)]
    second_owner: String,
    #[schema(value_type = U128String)]
    current_sqrt_price: String,
    amounts: MeteoraDammV2SplitAmountsResponse,
    first_position_after: MeteoraDammV2SplitStateResponse,
    second_position_after: MeteoraDammV2SplitStateResponse,
    numerators: MeteoraDammV2SplitNumeratorsResponse,
}

impl From<MeteoraDammV2SplitPositionEvent> for MeteoraDammV2SplitResponse {
    fn from(e: MeteoraDammV2SplitPositionEvent) -> Self {
        Self {
            first_position: e.first_position.to_string(),
            second_position: e.second_position.to_string(),
            first_owner: e.first_owner.to_string(),
            second_owner: e.second_owner.to_string(),
            current_sqrt_price: e.current_sqrt_price.to_string(),
            amounts: e.amounts.into(),
            first_position_after: e.first_position_after.into(),
            second_position_after: e.second_position_after.into(),
            numerators: e.numerators.into(),
        }
    }
}
