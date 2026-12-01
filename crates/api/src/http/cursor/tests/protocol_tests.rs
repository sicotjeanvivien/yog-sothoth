use super::decode_protocol_cursor;
use crate::http::cursor::encode_cursor;
use yog_core::{Cursor, domain::Protocol};

/// Mutation: the protocol not written to, or not read from, the wire — every page after the
/// first starting over.
#[test]
fn protocol_cursor_round_trip() {
    for &protocol in Protocol::all() {
        let encoded = encode_cursor(&Cursor::Protocol(protocol)).unwrap();
        assert_eq!(decode_protocol_cursor(&encoded).unwrap(), protocol);
    }
}
