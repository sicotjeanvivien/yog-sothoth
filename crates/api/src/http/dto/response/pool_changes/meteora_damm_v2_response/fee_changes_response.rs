use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{MeteoraDammV2DynamicFeeUpdate, MeteoraDammV2PoolFeesUpdate};

use super::bps_change_response::MeteoraDammV2BpsChangeResponse;
use super::dynamic_fee_change_response::MeteoraDammV2DynamicFeeChangeResponse;
use super::numerator_change_response::MeteoraDammV2NumeratorChangeResponse;

/// What a fee update changes, field by field.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MeteoraDammV2FeeChangesResponse {
    cliff_fee_numerator: MeteoraDammV2NumeratorChangeResponse,
    dynamic_fee: MeteoraDammV2DynamicFeeChangeResponse,
    compounding_fee_bps: MeteoraDammV2BpsChangeResponse,
}

impl From<MeteoraDammV2PoolFeesUpdate> for MeteoraDammV2FeeChangesResponse {
    fn from(update: MeteoraDammV2PoolFeesUpdate) -> Self {
        Self {
            cliff_fee_numerator: match update.cliff_fee_numerator {
                Some(value) => MeteoraDammV2NumeratorChangeResponse::Set {
                    value: value.to_string(),
                },
                None => MeteoraDammV2NumeratorChangeResponse::Unchanged,
            },
            dynamic_fee: match update.dynamic_fee {
                MeteoraDammV2DynamicFeeUpdate::Unchanged => {
                    MeteoraDammV2DynamicFeeChangeResponse::Unchanged
                }
                MeteoraDammV2DynamicFeeUpdate::Disabled => {
                    MeteoraDammV2DynamicFeeChangeResponse::Disabled
                }
                MeteoraDammV2DynamicFeeUpdate::Set(dynamic) => {
                    MeteoraDammV2DynamicFeeChangeResponse::Set(dynamic.into())
                }
            },
            compounding_fee_bps: match update.compounding_fee_bps {
                Some(value) => MeteoraDammV2BpsChangeResponse::Set { value },
                None => MeteoraDammV2BpsChangeResponse::Unchanged,
            },
        }
    }
}
