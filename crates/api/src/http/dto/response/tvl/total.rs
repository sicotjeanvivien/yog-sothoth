use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::TvlChangeTotal;

use crate::http::dto::schema::{SignedDecimal, UnsignedDecimal};

/// The protocols' TVL over a window, summed; each field unknown as soon as one protocol's is.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct TvlTotalResponse {
    #[schema(value_type = Option<UnsignedDecimal>)]
    end_tvl_usd: Option<Decimal>,
    #[schema(value_type = Option<UnsignedDecimal>)]
    start_tvl_usd: Option<Decimal>,
    #[schema(value_type = Option<UnsignedDecimal>)]
    discovered_tvl_usd: Option<Decimal>,
    #[schema(value_type = Option<SignedDecimal>)]
    change_usd: Option<Decimal>,
}

impl From<TvlChangeTotal> for TvlTotalResponse {
    fn from(total: TvlChangeTotal) -> Self {
        Self {
            end_tvl_usd: total.end_tvl_usd,
            start_tvl_usd: total.start_tvl_usd,
            discovered_tvl_usd: total.discovered_tvl_usd,
            change_usd: total.change_usd,
        }
    }
}
