use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use solana_pubkey::Pubkey;
use yog_core::domain::{Protocol, VestingUnlockCursor, VestingUnlockOrder, Window};

use super::{decode_b64_json, encode_b64_json, malformed, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VestingUnlockCursorWire {
    protocol: String,
    as_of: String,
    window: String,
    order: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    amount_usd: Option<String>,
    unlocks_at: String,
    pool: String,
    position: String,
}

fn vesting_unlock_order_tag(order: VestingUnlockOrder) -> &'static str {
    match order {
        VestingUnlockOrder::Time => "time",
        VestingUnlockOrder::Amount => "amount",
    }
}

pub(super) fn encode_vesting_unlock_cursor(c: &VestingUnlockCursor) -> Result<String, ApiError> {
    encode_b64_json(&VestingUnlockCursorWire {
        protocol: c.protocol.as_str().to_owned(),
        as_of: c.as_of.to_rfc3339(),
        window: c.window.as_str().to_owned(),
        order: vesting_unlock_order_tag(c.order).to_owned(),
        amount_usd: c.amount_usd.map(|v| v.to_string()),
        unlocks_at: c.unlocks_at.to_rfc3339(),
        pool: c.pool_address.to_string(),
        position: c.position.to_string(),
    })
}

/// A cursor of `protocol`'s releases over `window` in `order`; one of another list is refused.
pub(crate) fn decode_vesting_unlock_cursor(
    raw: &str,
    protocol: Protocol,
    window: Window,
    order: VestingUnlockOrder,
) -> Result<VestingUnlockCursor, ApiError> {
    let wire: VestingUnlockCursorWire = decode_b64_json(raw)?;
    if wire.protocol != protocol.as_str()
        || wire.window != window.as_str()
        || wire.order != vesting_unlock_order_tag(order)
    {
        return Err(ApiError::BadRequest(
            "invalid cursor: taken in another list".to_string(),
        ));
    }
    Ok(VestingUnlockCursor {
        protocol,
        as_of: parse_rfc3339(&wire.as_of)?,
        window,
        order,
        amount_usd: wire
            .amount_usd
            .map(|v| Decimal::from_str(&v).map_err(|_| malformed("amount")))
            .transpose()?,
        unlocks_at: parse_rfc3339(&wire.unlocks_at)?,
        pool_address: Pubkey::from_str(&wire.pool).map_err(|_| malformed("pool"))?,
        position: Pubkey::from_str(&wire.position).map_err(|_| malformed("position"))?,
    })
}
