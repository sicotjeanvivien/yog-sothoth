use chrono::{TimeZone, Utc};
use rust_decimal::Decimal;
use solana_pubkey::Pubkey;
use yog_core::domain::{SignalCursor, TokenActivityCursor, TokenCursor, Window};

use crate::http::error::ApiError;
use crate::testing::ts;

// ⚠️ With microseconds, as `fetched_at` has them: truncated to the second, a page skips or repeats a row.
const MICROS: i64 = 1_700_000_123_456_789;
pub(super) const VALID_DATE: &str = "2023-11-14T22:15:23Z";
pub(super) const VALID_MINT: &str = "11111111111111111111111111111111";

pub(super) fn signal_cursor() -> SignalCursor {
    SignalCursor {
        triggered_at: ts(1_700_000_123),
        id: 42,
    }
}

pub(super) fn token_cursor() -> TokenCursor {
    TokenCursor {
        fetched_at: Utc.timestamp_micros(MICROS).unwrap(),
        mint: Pubkey::new_unique(),
    }
}

pub(super) fn token_activity_cursor() -> TokenActivityCursor {
    TokenActivityCursor {
        window: Window::Week,
        last_hour: Utc.timestamp_micros(MICROS).unwrap(),
        volume_usd: Decimal::new(123_456_789_123_450, 6),
        mint: Pubkey::new_unique(),
    }
}

pub(super) fn assert_bad_request<T: std::fmt::Debug>(result: Result<T, ApiError>) {
    match result {
        Err(ApiError::BadRequest(_)) => {}
        other => panic!("expected BadRequest, got {other:?}"),
    }
}

pub(super) fn assert_refused_because<T: std::fmt::Debug>(
    result: Result<T, ApiError>,
    reason: &str,
) {
    match result {
        Err(ApiError::BadRequest(message)) => assert_eq!(message, reason),
        other => panic!("expected a refusal because {reason}, got {other:?}"),
    }
}

#[allow(nonstandard_style)]
pub(super) fn URL_SAFE_NO_PAD_ENCODE(s: &str) -> String {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    URL_SAFE_NO_PAD.encode(s.as_bytes())
}
