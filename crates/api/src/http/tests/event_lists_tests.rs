use axum::http::StatusCode;

use crate::testing::{get, pk};

/// Mutation: the pool of the path not looked up — an unknown pool answered empty, over a
/// window its list serves.
#[tokio::test]
async fn an_unknown_pool_has_no_events() {
    for uri in [
        format!("/api/pools/{}/swaps?window=7d", pk(42)),
        format!("/api/pools/{}/liquidity-changes?window=30d", pk(42)),
        format!("/api/pools/{}/position-changes?window=30d", pk(42)),
        format!("/api/pools/{}/position-fee-claims?window=30d", pk(42)),
        format!("/api/pools/{}/protocol-fee-claims?window=30d", pk(42)),
        format!("/api/pools/{}/reward-claims?window=30d", pk(42)),
        format!("/api/pools/{}/reward-changes?window=30d", pk(42)),
        format!("/api/pools/{}/pool-changes?window=30d", pk(42)),
    ] {
        let (status, content_type, _) = get(&uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(content_type, "application/problem+json", "{uri}");
    }
}

/// Mutation: the widest window not checked — every pool's swaps read over 7 days, a pool's over
/// 30 days its swaps are not kept, or a forged cursor's start past the day; or a cursor decoded
/// without its collection or scope — a page of another list followed.
#[tokio::test]
async fn a_window_past_a_lists_widest_or_a_cursor_of_another_list_is_refused() {
    use yog_core::{
        Cursor,
        domain::{EventCursor, EventScope},
    };
    let of = |scope| EventCursor {
        scope,
        from: crate::testing::ts(1_000),
        at: crate::testing::ts(2_000),
        signature: solana_signature::Signature::from([1; 64]),
        event_index: 0,
    };
    let encode = |cursor: Cursor| crate::http::cursor::encode_cursor(&cursor).unwrap();
    let recent = |scope| EventCursor {
        from: chrono::Utc::now() - chrono::Duration::hours(2),
        at: chrono::Utc::now() - chrono::Duration::hours(1),
        ..of(scope)
    };
    let liquidity = encode(Cursor::LiquidityChangeEvent(Box::new(recent(
        EventScope::All,
    ))));
    let all_swaps = encode(Cursor::SwapEvent(Box::new(recent(EventScope::All))));
    let fee_claims = encode(Cursor::PositionFeeClaimEvent(Box::new(recent(
        EventScope::All,
    ))));
    let forged = encode(Cursor::SwapEvent(Box::new(EventCursor {
        from: chrono::Utc::now() - chrono::Duration::days(8),
        ..recent(EventScope::All)
    })));
    let backwards = encode(Cursor::SwapEvent(Box::new(EventCursor {
        at: chrono::Utc::now() - chrono::Duration::hours(3),
        ..recent(EventScope::All)
    })));
    for uri in [
        "/api/swaps?window=7d".to_owned(),
        "/api/protocols/meteora_damm_v2/swaps?window=30d".to_owned(),
        format!("/api/pools/{}/swaps?window=30d", pk(1)),
        format!("/api/swaps?cursor={forged}"),
        format!("/api/swaps?cursor={backwards}"),
        "/api/protocols/meteora/liquidity-changes".to_owned(),
        format!("/api/swaps?cursor={liquidity}"),
        format!("/api/protocols/meteora_damm_v2/swaps?cursor={all_swaps}"),
        format!("/api/pools/{}/swaps?cursor={all_swaps}", pk(1)),
        "/api/protocols/meteora/position-changes".to_owned(),
        "/api/protocols/meteora/reward-claims".to_owned(),
        format!("/api/position-changes?cursor={all_swaps}"),
        format!("/api/reward-claims?cursor={fee_claims}"),
        format!("/api/protocol-fee-claims?cursor={fee_claims}"),
        format!("/api/position-fee-claims?cursor={liquidity}"),
        "/api/protocols/meteora/reward-changes".to_owned(),
        "/api/protocols/meteora/pool-changes".to_owned(),
        format!("/api/reward-changes?cursor={fee_claims}"),
        format!("/api/pool-changes?cursor={all_swaps}"),
    ] {
        let (status, content_type, detail) = get(&uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}: {detail}");
        assert_eq!(content_type, "application/problem+json", "{uri}");
    }
}
