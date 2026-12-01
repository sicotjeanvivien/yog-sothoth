use serde::Serialize;
use utoipa::ToSchema;

use crate::http::dto::schema::U128String;

/// A fee that falls with the time since activation.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MeteoraDammV2TimeSchedulerResponse {
    #[schema(value_type = U128String)]
    cliff_fee_numerator: String,
    number_of_period: u16,
    #[schema(value_type = U128String)]
    period_frequency: String,
    #[schema(value_type = U128String)]
    reduction_factor: String,
}

impl MeteoraDammV2TimeSchedulerResponse {
    pub(super) fn new(
        cliff_fee_numerator: u64,
        number_of_period: u16,
        period_frequency: u64,
        reduction_factor: u64,
    ) -> Self {
        Self {
            cliff_fee_numerator: cliff_fee_numerator.to_string(),
            number_of_period,
            period_frequency: period_frequency.to_string(),
            reduction_factor: reduction_factor.to_string(),
        }
    }
}
