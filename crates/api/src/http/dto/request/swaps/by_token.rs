//! Request DTO for `GET /api/swaps/by-token`.

mod sort_param;
mod token_activity_params;

use yog_core::domain::{TokenActivityCursor, Window};

use crate::http::{cursor::decode_token_activity_cursor, error::ApiError};

use sort_param::SortParam;
pub(crate) use token_activity_params::TokenActivityParams;

#[derive(Debug)]
pub(crate) struct ListTokenActivityRequest {
    pub(crate) window: Window,
    pub(crate) cursor: Option<TokenActivityCursor>,
    pub(crate) limit: i64,
}

impl ListTokenActivityRequest {
    pub(crate) fn parse(params: TokenActivityParams) -> Result<Self, ApiError> {
        crate::http::dto::request::validate_limit(params.limit)?;
        let SortParam::Volume = params.sort;
        let window = params.window.into();
        let cursor = params
            .cursor
            .as_deref()
            .map(|raw| {
                crate::http::dto::request::non_empty("cursor", raw)
                    .and_then(|raw| decode_token_activity_cursor(raw, window))
            })
            .transpose()?;
        Ok(Self {
            window,
            cursor,
            limit: params.limit,
        })
    }
}
