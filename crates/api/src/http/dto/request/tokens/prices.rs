//! Request DTO for `GET /api/tokens/{mint}/prices`.

mod token_prices_params;

use solana_pubkey::Pubkey;
use yog_core::domain::{TokenPriceCursor, Window};

use crate::http::{cursor::decode_token_price_cursor, error::ApiError};

pub(crate) use token_prices_params::TokenPricesParams;

#[derive(Debug)]
pub(crate) struct ListTokenPricesRequest {
    pub(crate) mint: Pubkey,
    pub(crate) window: Window,
    pub(crate) cursor: Option<TokenPriceCursor>,
    pub(crate) limit: i64,
}

impl ListTokenPricesRequest {
    pub(crate) fn parse(mint: &str, params: TokenPricesParams) -> Result<Self, ApiError> {
        let mint = crate::http::dto::request::parse_address(mint, "mint")?;
        crate::http::dto::request::validate_limit(params.limit)?;
        let cursor = params
            .cursor
            .as_deref()
            .map(|raw| {
                crate::http::dto::request::non_empty("cursor", raw)
                    .and_then(|raw| decode_token_price_cursor(raw, mint))
            })
            .transpose()?;
        Ok(Self {
            mint,
            window: params.window.into(),
            cursor,
            limit: params.limit,
        })
    }
}
