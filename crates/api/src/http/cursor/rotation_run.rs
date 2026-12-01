use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use solana_pubkey::Pubkey;
use yog_core::domain::{RotationRunCursor, RotationRunOrder, RotationRunScope, Window};

use super::{decode_b64_json, encode_b64_json, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RotationRunCursorWire {
    scope: String,
    window: String,
    as_of: String,
    order: String,
    volume_usd: String,
    started_at: String,
    pool: String,
}

fn rotation_run_scope_tag(scope: RotationRunScope) -> String {
    match scope {
        RotationRunScope::Protocol(protocol) => format!("protocol:{}", protocol.as_str()),
        RotationRunScope::Pool(pool) => format!("pool:{pool}"),
    }
}

fn rotation_run_order_tag(order: RotationRunOrder) -> &'static str {
    match order {
        RotationRunOrder::Volume => "volume",
        RotationRunOrder::At => "at",
    }
}

pub(super) fn encode_rotation_run_cursor(c: &RotationRunCursor) -> Result<String, ApiError> {
    encode_b64_json(&RotationRunCursorWire {
        scope: rotation_run_scope_tag(c.scope),
        window: c.window.as_str().to_owned(),
        as_of: c.as_of.to_rfc3339(),
        order: rotation_run_order_tag(c.order).to_owned(),
        volume_usd: c.volume_usd.to_string(),
        started_at: c.started_at.to_rfc3339(),
        pool: c.pool_address.to_string(),
    })
}

/// A cursor of `scope`'s runs over `window` in `order`; one of another list is refused.
pub(crate) fn decode_rotation_run_cursor(
    raw: &str,
    scope: RotationRunScope,
    window: Window,
    order: RotationRunOrder,
) -> Result<RotationRunCursor, ApiError> {
    let wire: RotationRunCursorWire = decode_b64_json(raw)?;
    if wire.scope != rotation_run_scope_tag(scope)
        || wire.window != window.as_str()
        || wire.order != rotation_run_order_tag(order)
    {
        return Err(ApiError::BadRequest(
            "invalid cursor: taken in another list".to_string(),
        ));
    }
    Ok(RotationRunCursor {
        scope,
        window,
        as_of: parse_rfc3339(&wire.as_of)?,
        order,
        volume_usd: Decimal::from_str(&wire.volume_usd)
            .map_err(|_| ApiError::BadRequest("invalid cursor: malformed volume".to_string()))?,
        started_at: parse_rfc3339(&wire.started_at)?,
        pool_address: Pubkey::from_str(&wire.pool)
            .map_err(|_| ApiError::BadRequest("invalid cursor: malformed pool".to_string()))?,
    })
}
