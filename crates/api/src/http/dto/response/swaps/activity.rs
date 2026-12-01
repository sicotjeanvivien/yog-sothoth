//! The swaps of a scope over a period or a bucket: the fields every swap row flattens in.
//! `poolHoursValued` of `poolHours` is the coverage.

mod meteora_damm_v2_response;

use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::SwapActivity;

use crate::http::dto::schema::{Count, UnsignedDecimal};

pub(super) use meteora_damm_v2_response::{SwapActivityMeteoraDammV2Response, meteora_damm_v2_of};

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response) struct SwapActivityResponse {
    #[schema(value_type = Count)]
    swaps: i64,
    #[schema(value_type = Option<UnsignedDecimal>)]
    volume_usd: Option<Decimal>,
    #[schema(value_type = Option<UnsignedDecimal>)]
    fees_usd: Option<Decimal>,
    #[schema(value_type = Option<UnsignedDecimal>)]
    lp_fees_usd: Option<Decimal>,
    #[schema(value_type = Option<UnsignedDecimal>)]
    protocol_fees_usd: Option<Decimal>,
    #[schema(value_type = Option<UnsignedDecimal>)]
    referral_fees_usd: Option<Decimal>,
    #[schema(value_type = Count)]
    pool_hours: i64,
    #[schema(value_type = Count)]
    pool_hours_valued: i64,
}

impl From<SwapActivity> for SwapActivityResponse {
    fn from(s: SwapActivity) -> Self {
        Self {
            swaps: s.swaps,
            volume_usd: s.volume_usd,
            fees_usd: s.fees_usd,
            lp_fees_usd: s.lp_fees_usd,
            protocol_fees_usd: s.protocol_fees_usd,
            referral_fees_usd: s.referral_fees_usd,
            pool_hours: s.pool_hours,
            pool_hours_valued: s.pool_hours_valued,
        }
    }
}
