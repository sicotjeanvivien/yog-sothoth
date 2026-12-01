use std::str::FromStr;

use serde::{Deserialize, Serialize};
use yog_core::domain::{EventCursor, EventScope};

use super::{decode_b64_json, encode_b64_json, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EventCursorWire {
    collection: String,
    scope: String,
    from: String,
    at: String,
    signature: String,
    event_index: u16,
}

/// The on-chain collections a page of events is read from: one shape of cursor for all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EventCollection {
    Swaps,
    LiquidityChanges,
    PoolCreations,
    PositionChanges,
    PositionFeeClaims,
    ProtocolFeeClaims,
    RewardClaims,
    RewardChanges,
    PoolChanges,
}

impl EventCollection {
    fn tag(self) -> &'static str {
        match self {
            Self::Swaps => "swaps",
            Self::LiquidityChanges => "liquidity-changes",
            Self::PoolCreations => "pool-creations",
            Self::PositionChanges => "position-changes",
            Self::PositionFeeClaims => "position-fee-claims",
            Self::ProtocolFeeClaims => "protocol-fee-claims",
            Self::RewardClaims => "reward-claims",
            Self::RewardChanges => "reward-changes",
            Self::PoolChanges => "pool-changes",
        }
    }
}

fn event_scope_tag(scope: EventScope) -> String {
    match scope {
        EventScope::All => "all".to_owned(),
        EventScope::Protocol(protocol) => format!("protocol:{}", protocol.as_str()),
        EventScope::Pool(pool) => format!("pool:{pool}"),
    }
}

pub(super) fn encode_event_cursor(
    collection: EventCollection,
    c: &EventCursor,
) -> Result<String, ApiError> {
    encode_b64_json(&EventCursorWire {
        collection: collection.tag().to_owned(),
        scope: event_scope_tag(c.scope),
        from: c.from.to_rfc3339(),
        at: c.at.to_rfc3339(),
        signature: c.signature.to_string(),
        event_index: c.event_index,
    })
}

/// A cursor of `collection`'s events in `scope`; one of another collection or scope is refused.
pub(crate) fn decode_event_cursor(
    raw: &str,
    collection: EventCollection,
    scope: EventScope,
) -> Result<EventCursor, ApiError> {
    let wire: EventCursorWire = decode_b64_json(raw)?;
    if wire.collection != collection.tag() || wire.scope != event_scope_tag(scope) {
        return Err(ApiError::BadRequest(
            "invalid cursor: taken in another list".to_string(),
        ));
    }
    Ok(EventCursor {
        scope,
        from: parse_rfc3339(&wire.from)?,
        at: parse_rfc3339(&wire.at)?,
        signature: solana_signature::Signature::from_str(&wire.signature)
            .map_err(|_| ApiError::BadRequest("invalid cursor: malformed signature".to_string()))?,
        event_index: wire.event_index,
    })
}

#[cfg(test)]
#[path = "tests/event_tests.rs"]
mod tests;
