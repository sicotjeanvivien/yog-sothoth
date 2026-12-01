use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use solana_pubkey::Pubkey;
use yog_core::domain::{Protocol, TokenTvlCursor, TokenTvlOrder};

use super::{decode_b64_json, encode_b64_json, malformed, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TokenTvlCursorWire {
    protocol: String,
    at: String,
    order: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    value: Option<String>,
    mint: String,
}

fn token_tvl_order_tag(order: TokenTvlOrder) -> &'static str {
    match order {
        TokenTvlOrder::Tvl => "tvl",
        TokenTvlOrder::Locked => "locked",
    }
}

pub(super) fn encode_token_tvl_cursor(c: &TokenTvlCursor) -> Result<String, ApiError> {
    encode_b64_json(&TokenTvlCursorWire {
        protocol: c.protocol.as_str().to_owned(),
        at: c.at.to_rfc3339(),
        order: token_tvl_order_tag(c.order).to_owned(),
        value: c.value.map(|v| v.to_string()),
        mint: c.mint.to_string(),
    })
}

/// A cursor of `protocol`'s tokens in `order`; one of another list is refused.
pub(crate) fn decode_token_tvl_cursor(
    raw: &str,
    protocol: Protocol,
    order: TokenTvlOrder,
) -> Result<TokenTvlCursor, ApiError> {
    let wire: TokenTvlCursorWire = decode_b64_json(raw)?;
    if wire.protocol != protocol.as_str() || wire.order != token_tvl_order_tag(order) {
        return Err(ApiError::BadRequest(
            "invalid cursor: taken in another list".to_string(),
        ));
    }
    let value = wire
        .value
        .map(|v| Decimal::from_str(&v).map_err(|_| malformed("value")))
        .transpose()?;
    // ⚠️ Only an unknown locked part has no value: a TVL key without one would match nothing.
    if order == TokenTvlOrder::Tvl && value.is_none() {
        return Err(malformed("value"));
    }
    Ok(TokenTvlCursor {
        protocol,
        at: parse_rfc3339(&wire.at)?,
        order,
        value,
        mint: Pubkey::from_str(&wire.mint).map_err(|_| malformed("mint"))?,
    })
}
