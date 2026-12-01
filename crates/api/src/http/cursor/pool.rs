use std::str::FromStr;

use serde::{Deserialize, Serialize};
use solana_pubkey::Pubkey;
use yog_core::domain::{PoolCursor, PoolScope};

use super::{decode_b64_json, encode_b64_json, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PoolCursorWire {
    scope: String,
    first_seen_at: String,
    pool: String,
}

fn scope_tag(scope: PoolScope) -> String {
    match scope {
        PoolScope::All => "all".to_owned(),
        PoolScope::Protocol(protocol) => format!("protocol:{}", protocol.as_str()),
        PoolScope::Token(mint) => format!("token:{mint}"),
    }
}

pub(super) fn encode_pool_cursor(c: &PoolCursor) -> Result<String, ApiError> {
    encode_b64_json(&PoolCursorWire {
        scope: scope_tag(c.scope),
        first_seen_at: c.first_seen_at.to_rfc3339(),
        pool: c.pool_address.to_string(),
    })
}

/// A cursor of the pools of `scope`; one of another scope is refused, its key from another list.
pub(crate) fn decode_pool_cursor(raw: &str, scope: PoolScope) -> Result<PoolCursor, ApiError> {
    let wire: PoolCursorWire = decode_b64_json(raw)?;
    if wire.scope != scope_tag(scope) {
        return Err(ApiError::BadRequest(
            "invalid cursor: taken in another list".to_string(),
        ));
    }
    Ok(PoolCursor {
        scope,
        first_seen_at: parse_rfc3339(&wire.first_seen_at)?,
        pool_address: Pubkey::from_str(&wire.pool)
            .map_err(|_| ApiError::BadRequest("invalid cursor: malformed pool".to_string()))?,
    })
}
