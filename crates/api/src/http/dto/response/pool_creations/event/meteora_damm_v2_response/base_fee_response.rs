use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{MeteoraDammV2BaseFee, MeteoraDammV2FeeDecay};

use super::market_cap_scheduler_response::MeteoraDammV2MarketCapSchedulerResponse;
use super::rate_limiter_response::MeteoraDammV2RateLimiterResponse;
use super::time_scheduler_response::MeteoraDammV2TimeSchedulerResponse;

/// The base fee, named by the `mode` cp-amm writes; a scheduler of 0 periods never moves.
#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub(super) enum MeteoraDammV2BaseFeeResponse {
    TimeSchedulerLinear(MeteoraDammV2TimeSchedulerResponse),
    TimeSchedulerExponential(MeteoraDammV2TimeSchedulerResponse),
    RateLimiter(MeteoraDammV2RateLimiterResponse),
    MarketCapSchedulerLinear(MeteoraDammV2MarketCapSchedulerResponse),
    MarketCapSchedulerExponential(MeteoraDammV2MarketCapSchedulerResponse),
}

impl From<MeteoraDammV2BaseFee> for MeteoraDammV2BaseFeeResponse {
    fn from(base: MeteoraDammV2BaseFee) -> Self {
        use MeteoraDammV2FeeDecay::{Exponential, Linear};
        match base {
            MeteoraDammV2BaseFee::TimeScheduler {
                decay,
                cliff_fee_numerator,
                number_of_period,
                period_frequency,
                reduction_factor,
            } => {
                let scheduler = MeteoraDammV2TimeSchedulerResponse::new(
                    cliff_fee_numerator,
                    number_of_period,
                    period_frequency,
                    reduction_factor,
                );
                match decay {
                    Linear => Self::TimeSchedulerLinear(scheduler),
                    Exponential => Self::TimeSchedulerExponential(scheduler),
                }
            }
            MeteoraDammV2BaseFee::RateLimiter {
                cliff_fee_numerator,
                fee_increment_bps,
                max_limiter_duration,
                max_fee_bps,
                reference_amount,
            } => Self::RateLimiter(MeteoraDammV2RateLimiterResponse::new(
                cliff_fee_numerator,
                fee_increment_bps,
                max_limiter_duration,
                max_fee_bps,
                reference_amount,
            )),
            MeteoraDammV2BaseFee::MarketCapScheduler {
                decay,
                cliff_fee_numerator,
                number_of_period,
                sqrt_price_step_bps,
                scheduler_expiration_duration,
                reduction_factor,
            } => {
                let scheduler = MeteoraDammV2MarketCapSchedulerResponse::new(
                    cliff_fee_numerator,
                    number_of_period,
                    sqrt_price_step_bps,
                    scheduler_expiration_duration,
                    reduction_factor,
                );
                match decay {
                    Linear => Self::MarketCapSchedulerLinear(scheduler),
                    Exponential => Self::MarketCapSchedulerExponential(scheduler),
                }
            }
        }
    }
}
