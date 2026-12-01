use super::decode_signal_cursor;
use crate::http::cursor::{encode_cursor, test_fixtures::signal_cursor};
use yog_core::Cursor;

#[test]
fn signal_cursor_round_trip() {
    let original = signal_cursor();
    let encoded = encode_cursor(&Cursor::Signal(original.clone())).unwrap();
    let decoded = decode_signal_cursor(&encoded).unwrap();
    assert_eq!(decoded, original);
}
