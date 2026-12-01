use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::TokenActivity;

use crate::http::dto::response::tokens::EmbeddedTokenResponse;
use crate::http::dto::schema::{Count, UnsignedDecimal};

/// ⚠️ A swap counts for both its tokens: the volumes add up to twice the total.
/// `poolHoursValued` of `poolHours` is the volume's coverage.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct TokenActivityResponse {
    token: EmbeddedTokenResponse,
    #[schema(value_type = UnsignedDecimal)]
    volume_usd: Decimal,
    /// Distinct pools holding the token with a swap in the window.
    #[schema(value_type = Count)]
    pools: i64,
    #[schema(value_type = Count)]
    pool_hours: i64,
    #[schema(value_type = Count)]
    pool_hours_valued: i64,
}

impl From<TokenActivity> for TokenActivityResponse {
    fn from(t: TokenActivity) -> Self {
        Self {
            token: EmbeddedTokenResponse::from_sources(Some(t.mint), t.metadata),
            volume_usd: t.volume_usd,
            pools: t.pools,
            pool_hours: t.pool_hours,
            pool_hours_valued: t.pool_hours_valued,
        }
    }
}
