use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{LiquidityTurnover, ProtocolLiquidityTurnover, Window};

use super::liquidity_turnover_response::LiquidityTurnoverResponse;
use super::protocol::ProtocolLiquidityTurnoverResponse;
use crate::application::{Measured, PeriodBounds};
use crate::http::dto::response::coverage_unit::CoverageUnitResponse;
use crate::http::dto::response::windows::{WindowPeriodResponse, WindowResponse};

/// `liquidity-turnover/totals`: `total` is every volume over every TVL, not a sum of the rows'.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LiquidityTurnoverTotalsResponse {
    window: WindowResponse,
    coverage_unit: CoverageUnitResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
    total: Option<LiquidityTurnoverResponse>,
    items: Vec<ProtocolLiquidityTurnoverResponse>,
}

impl LiquidityTurnoverTotalsResponse {
    pub(crate) fn new<P: PeriodBounds>(
        window: Window,
        measured: Measured<Vec<ProtocolLiquidityTurnover>, P>,
        total: Option<LiquidityTurnover>,
    ) -> Self {
        Self {
            window: window.into(),
            coverage_unit: window.into(),
            period: WindowPeriodResponse::of(window, measured.period),
            total: total.map(Into::into),
            items: measured.items.into_iter().map(Into::into).collect(),
        }
    }
}
