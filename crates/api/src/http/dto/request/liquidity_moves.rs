//! Request DTO for the lists of liquidity moves, under a protocol and under a pool.

use yog_core::domain::{
    LiquidityMoveCursor, LiquidityMoveList, LiquidityMoveOrder, LiquidityMoveScope, Window,
};

use crate::http::{cursor::decode_liquidity_move_cursor, error::ApiError};

mod kind_param;
mod liquidity_moves_params;
mod sort_param;

pub(crate) use liquidity_moves_params::LiquidityMovesParams;

#[derive(Debug)]
pub(crate) struct ListLiquidityMovesRequest {
    pub(crate) window: Window,
    pub(crate) list: LiquidityMoveList,
    pub(crate) order: LiquidityMoveOrder,
    pub(crate) cursor: Option<LiquidityMoveCursor>,
    pub(crate) limit: i64,
}

impl ListLiquidityMovesRequest {
    pub(crate) fn parse(
        params: LiquidityMovesParams,
        scope: LiquidityMoveScope,
    ) -> Result<Self, ApiError> {
        super::validate_limit(params.limit)?;
        let list = LiquidityMoveList {
            scope,
            kind: params.kind.map(Into::into),
        };
        let order = params.sort.into();
        let cursor = params
            .cursor
            .as_deref()
            .map(|raw| {
                super::non_empty("cursor", raw)
                    .and_then(|raw| decode_liquidity_move_cursor(raw, list, order))
            })
            .transpose()?;
        // ⚠️ A key outside its own window is forged; the end is checked by the service.
        if let Some(c) = &cursor
            && (c.at < c.as_of - c.window.duration() || c.at >= c.as_of)
        {
            return Err(ApiError::BadRequest(
                "invalid cursor: its window is not one this list serves".to_string(),
            ));
        }
        Ok(Self {
            window: params.window.into(),
            list,
            order,
            cursor,
            limit: params.limit,
        })
    }
}

#[cfg(test)]
#[path = "tests/liquidity_moves_tests.rs"]
mod tests;
