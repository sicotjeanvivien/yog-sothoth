use solana_pubkey::Pubkey;

use super::{EventCollection, decode_event_cursor};
use crate::http::cursor::encode_cursor;
use crate::testing::ts;
use yog_core::{
    Cursor,
    domain::{EventCursor, EventScope},
};

/// Mutation: a field of the event cursor dropped or renamed on one side of the wire, or a
/// collection encoded under another's tag — a page read back as another key, or refused.
#[test]
fn event_cursor_round_trip() {
    let cursor = EventCursor {
        scope: EventScope::Pool(Pubkey::new_from_array([3; 32])),
        from: ts(1_700_000_000),
        at: ts(1_700_000_123),
        signature: solana_signature::Signature::from([9; 64]),
        event_index: 7,
    };

    let boxed = || Box::new(cursor.clone());
    for (wrapped, collection) in [
        (Cursor::SwapEvent(boxed()), EventCollection::Swaps),
        (
            Cursor::LiquidityChangeEvent(boxed()),
            EventCollection::LiquidityChanges,
        ),
        (
            Cursor::PoolCreationEvent(boxed()),
            EventCollection::PoolCreations,
        ),
        (
            Cursor::PositionChangeEvent(boxed()),
            EventCollection::PositionChanges,
        ),
        (
            Cursor::PositionFeeClaimEvent(boxed()),
            EventCollection::PositionFeeClaims,
        ),
        (
            Cursor::ProtocolFeeClaimEvent(boxed()),
            EventCollection::ProtocolFeeClaims,
        ),
        (
            Cursor::RewardClaimEvent(boxed()),
            EventCollection::RewardClaims,
        ),
        (
            Cursor::RewardChangeEvent(boxed()),
            EventCollection::RewardChanges,
        ),
        (
            Cursor::PoolChangeEvent(boxed()),
            EventCollection::PoolChanges,
        ),
    ] {
        let encoded = encode_cursor(&wrapped).unwrap();
        let decoded = decode_event_cursor(&encoded, collection, cursor.scope).unwrap();

        assert_eq!(decoded, cursor, "{collection:?}");
    }
}
