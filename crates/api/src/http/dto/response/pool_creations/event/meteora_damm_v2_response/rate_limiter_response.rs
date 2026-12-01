use serde::Serialize;
use utoipa::ToSchema;

use crate::http::dto::schema::U128String;

/// A fee that rises with the size of a swap.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MeteoraDammV2RateLimiterResponse {
    #[schema(value_type = U128String)]
    cliff_fee_numerator: String,
    fee_increment_bps: u16,
    max_limiter_duration: u32,
    max_fee_bps: u32,
    #[schema(value_type = U128String)]
    reference_amount: String,
}

impl MeteoraDammV2RateLimiterResponse {
    pub(super) fn new(
        cliff_fee_numerator: u64,
        fee_increment_bps: u16,
        max_limiter_duration: u32,
        max_fee_bps: u32,
        reference_amount: u64,
    ) -> Self {
        Self {
            cliff_fee_numerator: cliff_fee_numerator.to_string(),
            fee_increment_bps,
            max_limiter_duration,
            max_fee_bps,
            reference_amount: reference_amount.to_string(),
        }
    }
}
