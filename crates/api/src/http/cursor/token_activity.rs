use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use solana_pubkey::Pubkey;
use yog_core::domain::{TokenActivityCursor, Window};

use super::{decode_b64_json, encode_b64_json, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TokenActivityCursorWire {
    window: String,
    last_hour: String,
    volume_usd: String,
    mint: String,
}

pub(super) fn encode_token_activity_cursor(c: &TokenActivityCursor) -> Result<String, ApiError> {
    encode_b64_json(&TokenActivityCursorWire {
        window: c.window.as_str().to_owned(),
        last_hour: c.last_hour.to_rfc3339(),
        volume_usd: c.volume_usd.to_string(),
        mint: c.mint.to_string(),
    })
}

/// A cursor of the ranking over `window`; one of another window is refused, its key from another
/// ranking.
pub(crate) fn decode_token_activity_cursor(
    raw: &str,
    window: Window,
) -> Result<TokenActivityCursor, ApiError> {
    let wire: TokenActivityCursorWire = decode_b64_json(raw)?;
    if wire.window != window.as_str() {
        return Err(ApiError::BadRequest(
            "invalid cursor: taken in another list".to_string(),
        ));
    }
    Ok(TokenActivityCursor {
        window,
        last_hour: parse_rfc3339(&wire.last_hour)?,
        volume_usd: Decimal::from_str(&wire.volume_usd)
            .map_err(|_| ApiError::BadRequest("invalid cursor: malformed volume".to_string()))?,
        mint: Pubkey::from_str(&wire.mint)
            .map_err(|_| ApiError::BadRequest("invalid cursor: malformed mint".to_string()))?,
    })
}

#[cfg(test)]
#[path = "tests/token_activity_tests.rs"]
mod tests;
