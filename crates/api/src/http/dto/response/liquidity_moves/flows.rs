use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::LiquidityFlows;

use crate::http::dto::schema::{Count, UnsignedDecimal};

/// The liquidity deposited at the pools' creation, added and removed; the sums skip the
/// moves not valued.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct LiquidityFlowsResponse {
    #[schema(value_type = UnsignedDecimal)]
    created_usd: Decimal,
    #[schema(value_type = UnsignedDecimal)]
    added_usd: Decimal,
    #[schema(value_type = UnsignedDecimal)]
    removed_usd: Decimal,
    #[schema(value_type = Count)]
    moves: i64,
    #[schema(value_type = Count)]
    moves_valued: i64,
}

impl From<LiquidityFlows> for LiquidityFlowsResponse {
    fn from(f: LiquidityFlows) -> Self {
        Self {
            created_usd: f.created_usd,
            added_usd: f.added_usd,
            removed_usd: f.removed_usd,
            moves: f.moves,
            moves_valued: f.moves_valued,
        }
    }
}
