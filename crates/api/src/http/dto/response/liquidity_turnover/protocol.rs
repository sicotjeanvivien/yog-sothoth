use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::ProtocolLiquidityTurnover;

use super::liquidity_turnover_response::LiquidityTurnoverResponse;
use crate::http::dto::response::protocols::ProtocolResponse;

/// A row of `liquidity-turnover/totals`.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProtocolLiquidityTurnoverResponse {
    protocol: ProtocolResponse,
    #[serde(flatten)]
    turnover: LiquidityTurnoverResponse,
    /// The close of the hour of the TVL reading divided by; `null` without one.
    tvl_at: Option<DateTime<Utc>>,
}

impl From<ProtocolLiquidityTurnover> for ProtocolLiquidityTurnoverResponse {
    fn from(row: ProtocolLiquidityTurnover) -> Self {
        Self {
            protocol: row.protocol.into(),
            turnover: row.turnover.into(),
            tvl_at: row.tvl_at,
        }
    }
}
