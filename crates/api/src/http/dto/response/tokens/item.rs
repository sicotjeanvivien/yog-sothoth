//! Response DTO for `GET /api/tokens/{mint}`: the token's identity and its latest price,
//! which a mint may not have yet.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{TokenEntry, TokenMetadata, TokenPrice};

use super::logo_uri;
use super::price::TokenPriceResponse;

/// The token detail payload.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TokenResponse {
    /// SPL mint address, base58.
    mint: String,

    /// Token symbol (e.g. "USDC"). `null` when DAS returned no
    /// Metaplex metadata.
    symbol: Option<String>,

    /// Token name (e.g. "USD Coin"). `null` for the same reason as
    /// `symbol`.
    name: Option<String>,

    /// Decimal precision of the mint.
    decimals: u8,

    /// Logo URL, as returned by DAS. `null` unless it is `http` or `https`.
    #[schema(format = "uri")]
    logo_uri: Option<String>,

    /// When the metadata was first fetched.
    fetched_at: DateTime<Utc>,

    /// When the metadata was last refreshed.
    last_refresh_at: DateTime<Utc>,

    /// Latest price observation, or `null` if the mint has never
    /// been priced.
    price: Option<TokenPriceResponse>,
}

impl TokenResponse {
    pub(crate) fn new(metadata: TokenMetadata, price: Option<TokenPrice>) -> Self {
        Self {
            mint: metadata.mint.to_string(),
            symbol: metadata.symbol,
            name: metadata.name,
            decimals: metadata.decimals,
            logo_uri: logo_uri(metadata.logo_uri),
            fetched_at: metadata.fetched_at,
            last_refresh_at: metadata.last_refresh_at,
            price: price.map(TokenPriceResponse::from),
        }
    }
}

impl From<TokenEntry> for TokenResponse {
    fn from(entry: TokenEntry) -> Self {
        Self::new(entry.metadata, entry.price)
    }
}
