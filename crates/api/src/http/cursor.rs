// The blob is URL-safe unpadded base64 over a JSON object.
// ⚠️ Unknown fields refused: a cursor of another list holding every field of this one would
// otherwise decode as one.
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use yog_core::Cursor;

use crate::http::error::ApiError;

mod announcement;
mod creator_births;
mod event;
mod liquidity_move;
mod live;
mod pool;
mod protocol;
mod rotation_run;
mod signal;
mod token;
mod token_activity;
mod token_price;
mod token_tvl;
mod vesting_unlock;

pub(crate) use announcement::decode_announcement_cursor;
pub(crate) use creator_births::decode_creator_births_cursor;
pub(crate) use event::{EventCollection, decode_event_cursor};
pub(crate) use liquidity_move::decode_liquidity_move_cursor;
pub(crate) use live::LiveCursor;
pub(crate) use pool::decode_pool_cursor;
pub(crate) use protocol::decode_protocol_cursor;
pub(crate) use rotation_run::decode_rotation_run_cursor;
pub(crate) use signal::decode_signal_cursor;
pub(crate) use token::decode_token_cursor;
pub(crate) use token_activity::decode_token_activity_cursor;
pub(crate) use token_price::decode_token_price_cursor;
pub(crate) use token_tvl::decode_token_tvl_cursor;
pub(crate) use vesting_unlock::decode_vesting_unlock_cursor;

pub(crate) fn encode_cursor_opt(cursor: Option<&Cursor>) -> Result<Option<String>, ApiError> {
    cursor.map(encode_cursor).transpose()
}

pub(crate) fn encode_cursor(cursor: &Cursor) -> Result<String, ApiError> {
    match cursor {
        Cursor::Signal(c) => signal::encode_signal_cursor(c),
        Cursor::TokenActivity(c) => token_activity::encode_token_activity_cursor(c),
        Cursor::LiquidityMove(c) => liquidity_move::encode_liquidity_move_cursor(c),
        Cursor::Pool(c) => pool::encode_pool_cursor(c),
        Cursor::Token(c) => token::encode_token_cursor(c),
        Cursor::TokenPrice(c) => token_price::encode_token_price_cursor(c),
        Cursor::SwapEvent(c) => event::encode_event_cursor(EventCollection::Swaps, c),
        Cursor::LiquidityChangeEvent(c) => {
            event::encode_event_cursor(EventCollection::LiquidityChanges, c)
        }
        Cursor::PoolCreationEvent(c) => {
            event::encode_event_cursor(EventCollection::PoolCreations, c)
        }
        Cursor::PositionChangeEvent(c) => {
            event::encode_event_cursor(EventCollection::PositionChanges, c)
        }
        Cursor::PositionFeeClaimEvent(c) => {
            event::encode_event_cursor(EventCollection::PositionFeeClaims, c)
        }
        Cursor::ProtocolFeeClaimEvent(c) => {
            event::encode_event_cursor(EventCollection::ProtocolFeeClaims, c)
        }
        Cursor::RewardClaimEvent(c) => event::encode_event_cursor(EventCollection::RewardClaims, c),
        Cursor::RewardChangeEvent(c) => {
            event::encode_event_cursor(EventCollection::RewardChanges, c)
        }
        Cursor::PoolChangeEvent(c) => event::encode_event_cursor(EventCollection::PoolChanges, c),
        Cursor::RotationRun(c) => rotation_run::encode_rotation_run_cursor(c),
        Cursor::TokenTvl(c) => token_tvl::encode_token_tvl_cursor(c),
        Cursor::VestingUnlock(c) => vesting_unlock::encode_vesting_unlock_cursor(c),
        Cursor::CreatorBirths(c) => creator_births::encode_creator_births_cursor(c),
        Cursor::Announcement(c) => announcement::encode_announcement_cursor(c),
        Cursor::Protocol(protocol) => protocol::encode_protocol_cursor(*protocol),
    }
}

fn encode_b64_json<T: Serialize>(value: &T) -> Result<String, ApiError> {
    let json = serde_json::to_vec(value)
        .map_err(|e| ApiError::Internal(format!("failed to encode cursor: {e}")))?;
    Ok(URL_SAFE_NO_PAD.encode(json))
}

fn decode_b64_json<T: for<'de> Deserialize<'de>>(raw: &str) -> Result<T, ApiError> {
    let bytes = URL_SAFE_NO_PAD
        .decode(raw)
        .map_err(|_| ApiError::BadRequest("invalid cursor: not valid base64".to_string()))?;
    serde_json::from_slice(&bytes)
        .map_err(|_| ApiError::BadRequest("invalid cursor: malformed payload".to_string()))
}

fn parse_rfc3339(raw: &str) -> Result<chrono::DateTime<chrono::Utc>, ApiError> {
    chrono::DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .map_err(|_| ApiError::BadRequest("invalid cursor: malformed timestamp".to_string()))
}

fn malformed(what: &str) -> ApiError {
    ApiError::BadRequest(format!("invalid cursor: malformed {what}"))
}

#[cfg(test)]
#[path = "tests/cursor_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cursor/tests/fixtures.rs"]
mod test_fixtures;
