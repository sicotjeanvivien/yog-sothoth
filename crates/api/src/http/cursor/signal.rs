use serde::{Deserialize, Serialize};
use yog_core::domain::SignalCursor;

use super::{decode_b64_json, encode_b64_json, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SignalCursorWire {
    triggered_at: String,
    id: i64,
}

pub(super) fn encode_signal_cursor(c: &SignalCursor) -> Result<String, ApiError> {
    encode_b64_json(&SignalCursorWire {
        triggered_at: c.triggered_at.to_rfc3339(),
        id: c.id,
    })
}

pub(crate) fn decode_signal_cursor(raw: &str) -> Result<SignalCursor, ApiError> {
    let wire: SignalCursorWire = decode_b64_json(raw)?;
    Ok(SignalCursor {
        triggered_at: parse_rfc3339(&wire.triggered_at)?,
        id: wire.id,
    })
}

#[cfg(test)]
#[path = "tests/signal_tests.rs"]
mod tests;
