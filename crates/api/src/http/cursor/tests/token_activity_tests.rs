use super::decode_token_activity_cursor;
use crate::http::cursor::{
    encode_cursor,
    test_fixtures::{
        URL_SAFE_NO_PAD_ENCODE, VALID_DATE, VALID_MINT, assert_refused_because,
        token_activity_cursor,
    },
};
use yog_core::{Cursor, domain::Window};

/// Mutation: the window lost, the date and the mint swapped, the date truncated to the second, or
/// the volume rounded or stripped of its final zero, which `Decimal`'s equality alone would not see.
#[test]
fn token_activity_cursor_round_trip() {
    let original = token_activity_cursor();
    let encoded = encode_cursor(&Cursor::TokenActivity(original.clone())).unwrap();
    let decoded = decode_token_activity_cursor(&encoded, Window::Week).unwrap();
    assert_eq!(decoded, original);
    assert_eq!(decoded.volume_usd.to_string(), "123456789.123450");
}

/// Mutation: the window not compared — a `7d` key followed in the `30d` or `1h` ranking.
#[test]
fn a_token_activity_cursor_of_another_window_is_refused() {
    let week = encode_cursor(&Cursor::TokenActivity(token_activity_cursor())).unwrap();
    for window in [Window::Month, Window::Hour, Window::Day] {
        assert_refused_because(
            decode_token_activity_cursor(&week, window),
            "invalid cursor: taken in another list",
        );
    }
}

/// Mutation: the window compared after the other fields — a damaged key of another ranking refused
/// as damaged, not as taken elsewhere.
#[test]
fn another_window_is_refused_before_a_damaged_field() {
    let damaged_week = URL_SAFE_NO_PAD_ENCODE(&format!(
        r#"{{"window":"7d","last_hour":"yesterday","volume_usd":"1.5","mint":"{VALID_MINT}"}}"#
    ));
    assert_refused_because(
        decode_token_activity_cursor(&damaged_week, Window::Month),
        "invalid cursor: taken in another list",
    );
}

/// Mutation: a cursor without `window` read as the request's.
#[test]
fn a_token_activity_cursor_without_its_window_is_refused() {
    let unwindowed = URL_SAFE_NO_PAD_ENCODE(&format!(
        r#"{{"last_hour":"{VALID_DATE}","volume_usd":"1.5","mint":"{VALID_MINT}"}}"#
    ));
    assert_refused_because(
        decode_token_activity_cursor(&unwindowed, Window::Week),
        "invalid cursor: malformed payload",
    );
}

/// Mutation: an unreadable date, volume or mint falling back to a default, resuming the list elsewhere.
#[test]
fn a_damaged_token_activity_cursor_is_refused_for_its_reason() {
    let damaged = |date: &str, volume: &str, mint: &str| {
        URL_SAFE_NO_PAD_ENCODE(&format!(
            r#"{{"window":"7d","last_hour":"{date}","volume_usd":"{volume}","mint":"{mint}"}}"#
        ))
    };
    assert!(
        decode_token_activity_cursor(&damaged(VALID_DATE, "1.5", VALID_MINT), Window::Week).is_ok()
    );
    assert_refused_because(
        decode_token_activity_cursor(&damaged("yesterday", "1.5", VALID_MINT), Window::Week),
        "invalid cursor: malformed timestamp",
    );
    assert_refused_because(
        decode_token_activity_cursor(&damaged(VALID_DATE, "a lot", VALID_MINT), Window::Week),
        "invalid cursor: malformed volume",
    );
    assert_refused_because(
        decode_token_activity_cursor(&damaged(VALID_DATE, "1.5", "not-a-mint"), Window::Week),
        "invalid cursor: malformed mint",
    );
}
