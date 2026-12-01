use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use yog_core::domain::{
    LiquidityMoveCursor, LiquidityMoveKind, LiquidityMoveList, LiquidityMoveOrder,
    LiquidityMoveScope, Window,
};

use super::{decode_b64_json, encode_b64_json, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LiquidityMoveCursorWire {
    scope: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kind: Option<String>,
    window: String,
    as_of: String,
    order: String,
    amount_usd: String,
    at: String,
    signature: String,
    event_index: i32,
}

fn liquidity_move_scope_tag(scope: LiquidityMoveScope) -> String {
    match scope {
        LiquidityMoveScope::Protocol(protocol) => format!("protocol:{}", protocol.as_str()),
        LiquidityMoveScope::Pool(pool) => format!("pool:{pool}"),
    }
}

fn order_tag(order: LiquidityMoveOrder) -> &'static str {
    match order {
        LiquidityMoveOrder::Amount => "amount",
        LiquidityMoveOrder::At => "at",
    }
}

pub(super) fn encode_liquidity_move_cursor(c: &LiquidityMoveCursor) -> Result<String, ApiError> {
    encode_b64_json(&LiquidityMoveCursorWire {
        scope: liquidity_move_scope_tag(c.list.scope),
        kind: c.list.kind.map(|k| k.as_str().to_owned()),
        window: c.window.as_str().to_owned(),
        as_of: c.as_of.to_rfc3339(),
        order: order_tag(c.order).to_owned(),
        amount_usd: c.amount_usd.to_string(),
        at: c.at.to_rfc3339(),
        signature: c.signature.clone(),
        event_index: c.event_index,
    })
}

/// A cursor of `list`'s moves in `order`; one of another scope, kind or order is refused, its
/// key meaningless here.
pub(crate) fn decode_liquidity_move_cursor(
    raw: &str,
    list: LiquidityMoveList,
    order: LiquidityMoveOrder,
) -> Result<LiquidityMoveCursor, ApiError> {
    let wire: LiquidityMoveCursorWire = decode_b64_json(raw)?;
    if wire.scope != liquidity_move_scope_tag(list.scope)
        || wire.kind.as_deref() != list.kind.map(LiquidityMoveKind::as_str)
    {
        return Err(ApiError::BadRequest(
            "invalid cursor: taken in another list".to_string(),
        ));
    }
    if wire.order != order_tag(order) {
        return Err(ApiError::BadRequest(
            "invalid cursor: taken in another order".to_string(),
        ));
    }
    Ok(LiquidityMoveCursor {
        list,
        window: [Window::Hour]
            .into_iter()
            .chain(Window::ALL)
            .find(|w| w.as_str() == wire.window)
            .ok_or_else(|| ApiError::BadRequest("invalid cursor: malformed window".to_string()))?,
        as_of: parse_rfc3339(&wire.as_of)?,
        order,
        amount_usd: Decimal::from_str(&wire.amount_usd)
            .map_err(|_| ApiError::BadRequest("invalid cursor: malformed amount".to_string()))?,
        at: parse_rfc3339(&wire.at)?,
        signature: wire.signature,
        event_index: wire.event_index,
    })
}

#[cfg(test)]
#[path = "tests/liquidity_move_tests.rs"]
mod tests;
