//! `/api/swaps/by-token`: a page of tokens by volume, over a window.

use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{TokenActivity, Window};

use super::by_token::TokenActivityResponse;
use crate::application::{Measured, PeriodBounds};
use crate::http::cursor::encode_cursor_opt;
use crate::http::dto::response::coverage_unit::CoverageUnitResponse;
use crate::http::dto::response::windows::{WindowPeriodResponse, WindowResponse};
use crate::http::error::ApiError;

/// The window envelope over a forward-only page: `prevCursor` is always `null`.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TokenActivityPageResponse {
    window: WindowResponse,
    coverage_unit: CoverageUnitResponse,
    #[serde(flatten)]
    period: WindowPeriodResponse,
    items: Vec<TokenActivityResponse>,
    next_cursor: Option<String>,
    prev_cursor: Option<String>,
    is_first: bool,
    is_last: bool,
}

impl TokenActivityPageResponse {
    pub(crate) fn new<P: PeriodBounds>(
        window: Window,
        measured: Measured<yog_core::Page<TokenActivity>, P>,
    ) -> Result<Self, ApiError> {
        let page = measured.items;
        Ok(Self {
            window: window.into(),
            coverage_unit: window.into(),
            period: WindowPeriodResponse::of(window, measured.period),
            next_cursor: encode_cursor_opt(page.next_cursor.as_ref())?,
            prev_cursor: encode_cursor_opt(page.prev_cursor.as_ref())?,
            is_first: page.is_first,
            is_last: page.is_last,
            items: page
                .items
                .into_iter()
                .map(TokenActivityResponse::from)
                .collect(),
        })
    }
}
