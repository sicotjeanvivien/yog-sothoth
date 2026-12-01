use serde::Serialize;
use utoipa::ToSchema;

use crate::http::dto::schema::U128String;

/// A fee that falls as the price rises from its first value.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MeteoraDammV2MarketCapSchedulerResponse {
    #[schema(value_type = U128String)]
    cliff_fee_numerator: String,
    number_of_period: u16,
    sqrt_price_step_bps: u32,
    scheduler_expiration_duration: u32,
    #[schema(value_type = U128String)]
    reduction_factor: String,
}

impl MeteoraDammV2MarketCapSchedulerResponse {
    pub(super) fn new(
        cliff_fee_numerator: u64,
        number_of_period: u16,
        sqrt_price_step_bps: u32,
        scheduler_expiration_duration: u32,
        reduction_factor: u64,
    ) -> Self {
        Self {
            cliff_fee_numerator: cliff_fee_numerator.to_string(),
            number_of_period,
            sqrt_price_step_bps,
            scheduler_expiration_duration,
            reduction_factor: reduction_factor.to_string(),
        }
    }
}
