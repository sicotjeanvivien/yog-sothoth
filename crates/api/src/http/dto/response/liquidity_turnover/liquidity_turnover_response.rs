use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::LiquidityTurnover;

use crate::http::dto::schema::{Count, UnsignedDecimal};

/// How many times the liquidity deposited changed hands over the window, its coverage that of the
/// volume; `turnover` is `null` without a volume, or a TVL above 0.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct LiquidityTurnoverResponse {
    #[schema(value_type = Option<UnsignedDecimal>)]
    turnover: Option<Decimal>,
    #[schema(value_type = Count)]
    pool_hours: i64,
    #[schema(value_type = Count)]
    pool_hours_valued: i64,
}

impl From<LiquidityTurnover> for LiquidityTurnoverResponse {
    fn from(turnover: LiquidityTurnover) -> Self {
        Self {
            turnover: turnover.turnover,
            pool_hours: turnover.pool_hours,
            pool_hours_valued: turnover.pool_hours_valued,
        }
    }
}
