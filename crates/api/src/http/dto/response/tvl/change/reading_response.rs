use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::TvlReading;

use crate::http::dto::schema::UnsignedDecimal;

/// The TVL at `at`, the close of the hour it was measured in.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct TvlReadingResponse {
    at: DateTime<Utc>,
    #[schema(value_type = Option<UnsignedDecimal>)]
    tvl_usd: Option<Decimal>,
}

impl From<TvlReading> for TvlReadingResponse {
    fn from(r: TvlReading) -> Self {
        Self {
            at: r.at,
            tvl_usd: r.tvl_usd,
        }
    }
}
