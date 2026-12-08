use std::str::FromStr;

use serde::{Deserialize, Serialize};
use solana_pubkey::Pubkey;
use yog_core::domain::{CreatorBirthsCursor, Protocol, Window};

use super::{decode_b64_json, encode_b64_json, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CreatorBirthsCursorWire {
    protocol: String,
    window: String,
    as_of: String,
    pools: i64,
    creator: String,
}

pub(super) fn encode_creator_births_cursor(c: &CreatorBirthsCursor) -> Result<String, ApiError> {
    encode_b64_json(&CreatorBirthsCursorWire {
        protocol: c.protocol.as_str().to_owned(),
        window: c.window.as_str().to_owned(),
        as_of: c.as_of.to_rfc3339(),
        pools: c.pools,
        creator: c.creator.to_string(),
    })
}

/// A cursor of `protocol`'s creators over `window`; one of another list is refused.
pub(crate) fn decode_creator_births_cursor(
    raw: &str,
    protocol: Protocol,
    window: Window,
) -> Result<CreatorBirthsCursor, ApiError> {
    let wire: CreatorBirthsCursorWire = decode_b64_json(raw)?;
    if wire.protocol != protocol.as_str() || wire.window != window.as_str() {
        return Err(ApiError::BadRequest(
            "invalid cursor: taken in another list".to_string(),
        ));
    }
    Ok(CreatorBirthsCursor {
        protocol,
        window,
        as_of: parse_rfc3339(&wire.as_of)?,
        pools: wire.pools,
        creator: Pubkey::from_str(&wire.creator)
            .map_err(|_| ApiError::BadRequest("invalid cursor: malformed creator".to_string()))?,
    })
}
