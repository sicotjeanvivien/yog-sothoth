use serde::{Deserialize, Serialize};
use solana_pubkey::Pubkey;
use yog_core::domain::TokenPriceCursor;

use super::{decode_b64_json, encode_b64_json, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TokenPriceCursorWire {
    mint: String,
    from: String,
    fetched_at: String,
}

pub(super) fn encode_token_price_cursor(c: &TokenPriceCursor) -> Result<String, ApiError> {
    encode_b64_json(&TokenPriceCursorWire {
        mint: c.mint.to_string(),
        from: c.from.to_rfc3339(),
        fetched_at: c.fetched_at.to_rfc3339(),
    })
}

/// A cursor of `mint`'s prices; one of another mint is refused.
pub(crate) fn decode_token_price_cursor(
    raw: &str,
    mint: Pubkey,
) -> Result<TokenPriceCursor, ApiError> {
    let wire: TokenPriceCursorWire = decode_b64_json(raw)?;
    if wire.mint != mint.to_string() {
        return Err(ApiError::BadRequest(
            "invalid cursor: taken in another list".to_string(),
        ));
    }
    Ok(TokenPriceCursor {
        mint,
        from: parse_rfc3339(&wire.from)?,
        fetched_at: parse_rfc3339(&wire.fetched_at)?,
    })
}

#[cfg(test)]
#[path = "tests/token_price_tests.rs"]
mod tests;
