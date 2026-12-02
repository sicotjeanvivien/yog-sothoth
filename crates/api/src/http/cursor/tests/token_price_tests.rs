use chrono::{TimeZone, Utc};
use solana_pubkey::Pubkey;

use super::decode_token_price_cursor;
use crate::http::cursor::encode_cursor;
use yog_core::{Cursor, domain::TokenPriceCursor};

/// Mutation: `from` and `fetched_at` swapped, or a date truncated to the second.
#[test]
fn token_price_cursor_round_trip() {
    let original = TokenPriceCursor {
        mint: Pubkey::new_unique(),
        from: Utc.timestamp_micros(1_700_000_000_123_456).unwrap(),
        fetched_at: Utc.timestamp_micros(1_700_000_123_654_321).unwrap(),
    };
    let encoded = encode_cursor(&Cursor::TokenPrice(Box::new(original.clone()))).unwrap();
    assert_eq!(
        decode_token_price_cursor(&encoded, original.mint).unwrap(),
        original
    );
}
