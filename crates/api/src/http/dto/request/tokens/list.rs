//! Request DTO for `GET /api/tokens`.

mod tokens_params;

use yog_core::domain::TokenCursor;

use crate::http::{cursor::decode_token_cursor, error::ApiError};

pub(crate) use tokens_params::TokensParams;

#[derive(Debug)]
pub(crate) struct ListTokensRequest {
    pub(crate) cursor: Option<TokenCursor>,
    pub(crate) limit: i64,
}

impl ListTokensRequest {
    pub(crate) fn parse(params: TokensParams) -> Result<Self, ApiError> {
        crate::http::dto::request::validate_limit(params.limit)?;
        let cursor = params
            .cursor
            .as_deref()
            .map(|raw| {
                crate::http::dto::request::non_empty("cursor", raw).and_then(decode_token_cursor)
            })
            .transpose()?;
        Ok(Self {
            cursor,
            limit: params.limit,
        })
    }
}
