use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2DynamicFee;

use crate::http::dto::schema::U128String;

/// The volatility fee added on top of the base fee.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response) struct MeteoraDammV2DynamicFeeResponse {
    bin_step: u16,
    #[schema(value_type = U128String)]
    bin_step_u128: String,
    filter_period: u16,
    decay_period: u16,
    reduction_factor: u16,
    max_volatility_accumulator: u32,
    variable_fee_control: u32,
}

impl From<MeteoraDammV2DynamicFee> for MeteoraDammV2DynamicFeeResponse {
    fn from(dynamic: MeteoraDammV2DynamicFee) -> Self {
        Self {
            bin_step: dynamic.bin_step,
            bin_step_u128: dynamic.bin_step_u128.to_string(),
            filter_period: dynamic.filter_period,
            decay_period: dynamic.decay_period,
            reduction_factor: dynamic.reduction_factor,
            max_volatility_accumulator: dynamic.max_volatility_accumulator,
            variable_fee_control: dynamic.variable_fee_control,
        }
    }
}
