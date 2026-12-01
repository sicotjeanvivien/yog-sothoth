use super::decode_token_cursor;
use crate::http::cursor::{
    encode_cursor,
    test_fixtures::{
        URL_SAFE_NO_PAD_ENCODE, VALID_DATE, VALID_MINT, assert_refused_because, token_cursor,
    },
};
use yog_core::Cursor;

/// Mutation: the date and the mint swapped, or the date truncated to the second.
#[test]
fn token_cursor_round_trip() {
    let original = token_cursor();
    let encoded = encode_cursor(&Cursor::Token(original.clone())).unwrap();
    assert_eq!(decode_token_cursor(&encoded).unwrap(), original);
}

/// Mutation: an unreadable date or mint falling back to a default, resuming the list elsewhere.
#[test]
fn a_damaged_token_cursor_is_refused_for_its_reason() {
    let damaged = |date: &str, mint: &str| {
        URL_SAFE_NO_PAD_ENCODE(&format!(r#"{{"fetched_at":"{date}","mint":"{mint}"}}"#))
    };
    assert!(decode_token_cursor(&damaged(VALID_DATE, VALID_MINT)).is_ok());
    assert_refused_because(
        decode_token_cursor(&damaged("yesterday", VALID_MINT)),
        "invalid cursor: malformed timestamp",
    );
    assert_refused_because(
        decode_token_cursor(&damaged(VALID_DATE, "not-a-mint")),
        "invalid cursor: malformed mint",
    );
}
