//! The row of a protocol's `position-first-deposits` measure, `totals` and `series`: the first
//! deposits, with their coverage, `depositsValued` of `deposits`.

use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{PositionFirstDeposits, Protocol};

use crate::http::dto::response::protocols::ProtocolResponse;
use crate::http::dto::schema::{Count, UnsignedDecimal};

/// The mean and the median skip the deposits not valued; both `null` when none is.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtocolPositionFirstDepositsResponse {
    protocol: ProtocolResponse,
    #[schema(value_type = Count)]
    deposits: i64,
    #[schema(value_type = Count)]
    deposits_valued: i64,
    #[schema(value_type = Option<UnsignedDecimal>)]
    mean_usd: Option<Decimal>,
    #[schema(value_type = Option<UnsignedDecimal>)]
    median_usd: Option<Decimal>,
}

impl ProtocolPositionFirstDepositsResponse {
    pub(crate) fn new(protocol: Protocol, totals: PositionFirstDeposits) -> Self {
        Self {
            protocol: protocol.into(),
            deposits: totals.deposits,
            deposits_valued: totals.deposits_valued,
            mean_usd: totals.mean_usd,
            median_usd: totals.median_usd,
        }
    }
}
