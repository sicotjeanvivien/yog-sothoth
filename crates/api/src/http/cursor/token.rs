use std::str::FromStr;

use serde::{Deserialize, Serialize};
use solana_pubkey::Pubkey;
use yog_core::domain::TokenCursor;

use super::{decode_b64_json, encode_b64_json, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TokenCursorWire {
    fetched_at: String,
    mint: String,
}

pub(super) fn encode_token_cursor(c: &TokenCursor) -> Result<String, ApiError> {
    encode_b64_json(&TokenCursorWire {
        fetched_at: c.fetched_at.to_rfc3339(),
        mint: c.mint.to_string(),
    })
}

pub(crate) fn decode_token_cursor(raw: &str) -> Result<TokenCursor, ApiError> {
    let wire: TokenCursorWire = decode_b64_json(raw)?;
    Ok(TokenCursor {
        fetched_at: parse_rfc3339(&wire.fetched_at)?,
        mint: Pubkey::from_str(&wire.mint)
            .map_err(|_| ApiError::BadRequest("invalid cursor: malformed mint".to_string()))?,
    })
}

#[cfg(test)]
#[path = "tests/token_tests.rs"]
mod tests;
