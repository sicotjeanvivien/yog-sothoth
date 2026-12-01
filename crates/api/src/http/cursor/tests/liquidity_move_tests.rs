use rust_decimal::Decimal;
use solana_pubkey::Pubkey;

use super::decode_liquidity_move_cursor;
use crate::http::cursor::encode_cursor;
use crate::testing::ts;
use yog_core::{
    Cursor,
    domain::{
        LiquidityMoveCursor, LiquidityMoveKind, LiquidityMoveList, LiquidityMoveOrder,
        LiquidityMoveScope, Protocol, Window,
    },
};

/// Mutation: the scope, the kind or the window not written to, or not read from, the wire — a
/// page of a pool followed under its protocol, of the creations over every move, compared on a
/// default, or the last hour's refused.
#[test]
fn liquidity_move_cursor_round_trip() {
    for window in [Window::Hour, Window::Week] {
        liquidity_move_cursor_round_trips_over(window);
    }
}

fn liquidity_move_cursor_round_trips_over(window: Window) {
    let scope = LiquidityMoveScope::Pool(Pubkey::new_unique());
    let list = LiquidityMoveList {
        scope,
        kind: Some(LiquidityMoveKind::Create),
    };
    let original = LiquidityMoveCursor {
        list,
        window,
        as_of: ts(1_700_000_400),
        order: LiquidityMoveOrder::At,
        amount_usd: Decimal::new(12_345, 2),
        at: ts(1_700_000_123),
        signature: "sig".to_owned(),
        event_index: 3,
    };
    let encoded = encode_cursor(&Cursor::LiquidityMove(Box::new(original.clone()))).unwrap();
    let decoded = decode_liquidity_move_cursor(&encoded, list, LiquidityMoveOrder::At).unwrap();
    let elsewhere = LiquidityMoveList {
        scope: LiquidityMoveScope::Protocol(Protocol::MeteoraDammV2),
        ..list
    };
    let every_kind = LiquidityMoveList { kind: None, ..list };
    assert_eq!(decoded, original);
    assert!(decode_liquidity_move_cursor(&encoded, elsewhere, LiquidityMoveOrder::At).is_err());
    assert!(decode_liquidity_move_cursor(&encoded, every_kind, LiquidityMoveOrder::At).is_err());
}
