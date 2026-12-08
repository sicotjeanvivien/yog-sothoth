use solana_pubkey::Pubkey;

use super::test_fixtures::{
    URL_SAFE_NO_PAD_ENCODE, VALID_DATE, VALID_MINT, assert_bad_request, assert_refused_because,
    signal_cursor, token_activity_cursor, token_cursor,
};
use super::{
    decode_creator_births_cursor, decode_signal_cursor, decode_token_activity_cursor,
    decode_token_cursor, encode_cursor, encode_cursor_opt,
};
use crate::testing::ts;
use yog_core::{
    Cursor,
    domain::{CreatorBirthsCursor, Protocol, TokenPriceCursor, Window},
};

#[test]
fn encode_cursor_opt_none_yields_none() {
    let result = encode_cursor_opt(None).unwrap();
    assert!(result.is_none());
}

#[test]
fn encode_cursor_opt_some_yields_some() {
    let cursor = Cursor::Signal(signal_cursor());
    let result = encode_cursor_opt(Some(&cursor)).unwrap();
    assert!(result.is_some());
}

#[test]
fn encoded_cursor_is_url_safe_base64() {
    // No '+', '/' or '=': safe in a query string without percent-encoding.
    let encoded = encode_cursor(&Cursor::Signal(signal_cursor())).unwrap();
    assert!(!encoded.contains('+'));
    assert!(!encoded.contains('/'));
    assert!(!encoded.contains('='));
    assert!(
        encoded
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    );
}

#[test]
fn rejects_non_base64() {
    // '!' is outside the base64url alphabet.
    assert_bad_request(decode_signal_cursor("not!base64!"));
}

#[test]
fn rejects_valid_base64_but_not_json() {
    // "hello" base64url-encoded — decodes to bytes, but not to JSON.
    let garbage = URL_SAFE_NO_PAD_ENCODE("hello");
    assert_bad_request(decode_signal_cursor(&garbage));
}

#[test]
fn rejects_json_with_wrong_shape() {
    // Valid JSON, valid base64, but missing the expected fields.
    let blob = URL_SAFE_NO_PAD_ENCODE(r#"{"foo":"bar"}"#);
    assert_bad_request(decode_signal_cursor(&blob));
}

#[test]
fn rejects_malformed_timestamp() {
    // ⚠️ The real wire field names, or serde rejects a missing field before the timestamp parses.
    let blob = URL_SAFE_NO_PAD_ENCODE(r#"{"triggered_at":"yesterday","id":1}"#);
    assert_bad_request(decode_signal_cursor(&blob));
}

#[test]
fn rejects_empty_string() {
    // Empty string is valid base64 (empty bytes) but not valid JSON.
    assert_bad_request(decode_signal_cursor(""));
}

/// Mutation: `deny_unknown_fields` removed from either format; a price cursor holds every field of
/// a token cursor, and would resume the token list at a price's date.
#[test]
fn a_cursor_of_the_other_list_or_with_an_unknown_field_is_refused() {
    let malformed = "invalid cursor: malformed payload";
    let price = encode_cursor(&Cursor::TokenPrice(Box::new(TokenPriceCursor {
        mint: Pubkey::new_unique(),
        from: ts(1_700_000_000),
        fetched_at: ts(1_700_000_123),
    })))
    .unwrap();
    assert_refused_because(decode_token_cursor(&price), malformed);

    let token = encode_cursor(&Cursor::Token(token_cursor())).unwrap();
    let activity = encode_cursor(&Cursor::TokenActivity(token_activity_cursor())).unwrap();
    assert_refused_because(
        decode_token_activity_cursor(&token, Window::Week),
        malformed,
    );
    assert_refused_because(decode_token_cursor(&activity), malformed);

    assert_refused_because(
        decode_token_cursor(&URL_SAFE_NO_PAD_ENCODE(&format!(
            r#"{{"fetched_at":"{VALID_DATE}","mint":"{VALID_MINT}","extra":1}}"#
        ))),
        malformed,
    );
    assert_refused_because(
        decode_token_activity_cursor(
            &URL_SAFE_NO_PAD_ENCODE(&format!(
                r#"{{"window":"7d","last_hour":"{VALID_DATE}","volume_usd":"1","mint":"{VALID_MINT}","extra":1}}"#
            )),
            Window::Week,
        ),
        malformed,
    );
}

/// Mutation: the protocol, the window, the end or the key not written to, or not read from, the
/// wire — a page followed under another protocol or window, or resumed over another end.
#[test]
fn a_creators_cursor_round_trips_and_is_refused_in_another_list() {
    let original = CreatorBirthsCursor {
        protocol: Protocol::MeteoraDammV2,
        window: Window::Week,
        as_of: ts(1_700_000_400),
        pools: 7,
        creator: Pubkey::new_unique(),
    };
    let encoded = encode_cursor(&Cursor::CreatorBirths(Box::new(original))).unwrap();
    let another_list = "invalid cursor: taken in another list";

    assert_eq!(
        decode_creator_births_cursor(&encoded, Protocol::MeteoraDammV2, Window::Week).unwrap(),
        original
    );
    assert_refused_because(
        decode_creator_births_cursor(&encoded, Protocol::MeteoraDlmm, Window::Week),
        another_list,
    );
    assert_refused_because(
        decode_creator_births_cursor(&encoded, Protocol::MeteoraDammV2, Window::Day),
        another_list,
    );
}
