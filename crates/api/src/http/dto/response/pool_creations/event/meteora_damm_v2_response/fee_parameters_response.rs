//! The fee parameters of a DAMM v2 pool creation and of a fee update, as cp-amm writes them: a
//! fee is a numerator over 1e9, a scheduler's period a slot or a second as the creation's
//! `activationType` says. Each state is named, never `null`, which says the blob is unread.

use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2PoolFees;

use super::base_fee_response::MeteoraDammV2BaseFeeResponse;
use super::dynamic_fee_state_response::MeteoraDammV2DynamicFeeStateResponse;

/// The fees a pool is created with.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MeteoraDammV2FeeParametersResponse {
    base_fee: MeteoraDammV2BaseFeeResponse,
    compounding_fee_bps: u16,
    dynamic_fee: MeteoraDammV2DynamicFeeStateResponse,
}

impl From<MeteoraDammV2PoolFees> for MeteoraDammV2FeeParametersResponse {
    fn from(fees: MeteoraDammV2PoolFees) -> Self {
        Self {
            base_fee: fees.base_fee.into(),
            compounding_fee_bps: fees.compounding_fee_bps,
            dynamic_fee: match fees.dynamic_fee {
                Some(dynamic) => MeteoraDammV2DynamicFeeStateResponse::On(dynamic.into()),
                None => MeteoraDammV2DynamicFeeStateResponse::Off,
            },
        }
    }
}
