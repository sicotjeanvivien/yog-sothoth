use serde::{Deserialize, Serialize};
use yog_core::domain::Protocol;

use super::{decode_b64_json, encode_b64_json};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProtocolCursorWire {
    protocol: String,
}

pub(super) fn encode_protocol_cursor(protocol: Protocol) -> Result<String, ApiError> {
    encode_b64_json(&ProtocolCursorWire {
        protocol: protocol.as_str().to_owned(),
    })
}

/// A cursor of the protocol catalogue; a protocol this build does not know is refused.
pub(crate) fn decode_protocol_cursor(raw: &str) -> Result<Protocol, ApiError> {
    let wire: ProtocolCursorWire = decode_b64_json(raw)?;
    Protocol::all()
        .iter()
        .copied()
        .find(|protocol| protocol.as_str() == wire.protocol)
        .ok_or_else(|| ApiError::BadRequest("invalid cursor: unknown protocol".to_string()))
}

#[cfg(test)]
#[path = "tests/protocol_tests.rs"]
mod tests;
