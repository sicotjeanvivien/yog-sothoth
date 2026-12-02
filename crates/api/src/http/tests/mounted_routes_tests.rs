use axum::http::StatusCode;

use crate::testing::get;

/// The control: each on-chain event route reaches its handler.
#[tokio::test]
async fn the_event_routes_are_mounted() {
    for uri in [
        "/api/swaps",
        "/api/swaps?window=24h&limit=200",
        "/api/protocols/meteora_damm_v2/swaps",
        "/api/liquidity-changes?window=30d",
        "/api/protocols/meteora_damm_v2/liquidity-changes",
        "/api/pool-creations?window=7d",
        "/api/protocols/meteora_damm_v2/pool-creations",
        "/api/position-changes?window=30d",
        "/api/protocols/meteora_damm_v2/position-changes",
        "/api/position-fee-claims?window=30d",
        "/api/protocols/meteora_damm_v2/position-fee-claims",
        "/api/protocol-fee-claims?window=30d",
        "/api/protocols/meteora_damm_v2/protocol-fee-claims",
        "/api/reward-claims?window=30d",
        "/api/protocols/meteora_damm_v2/reward-claims",
        "/api/reward-changes?window=30d",
        "/api/protocols/meteora_damm_v2/reward-changes",
        "/api/pool-changes?window=30d",
        "/api/protocols/meteora_damm_v2/pool-changes",
    ] {
        let (status, _, body) = get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    }
}

/// The control: each produced route reaches its handler on a known protocol.
#[tokio::test]
async fn the_produced_routes_are_mounted() {
    for uri in [
        "/api/swaps/totals?window=7d&offset=7d",
        "/api/swaps/series?interval=1h",
        "/api/swaps/series?window=30d&interval=1d",
        "/api/swaps/by-token?window=7d&limit=10",
        "/api/protocols/meteora_damm_v2/swaps/totals",
        "/api/protocols/meteora_damm_v2/swaps/series?interval=1h",
        "/api/protocols/meteora_damm_v2/swaps/series?interval=1d",
        "/api/pool-creations/totals",
        "/api/pool-creations/series?interval=1h",
        "/api/pool-creations/series?interval=1d",
        "/api/protocols/meteora_damm_v2/pool-creations/totals",
        "/api/protocols/meteora_damm_v2/pool-creations/series?interval=1h",
        "/api/protocols/meteora_damm_v2/pool-creations/series?interval=1d",
        "/api/protocols/meteora_damm_v2/liquidity-moves/totals",
        "/api/protocols/meteora_damm_v2/liquidity-moves/series?interval=1h",
        "/api/protocols/meteora_damm_v2/liquidity-moves/series?window=30d&interval=1d",
        "/api/protocols/meteora_damm_v2/position-changes/totals?window=7d",
        "/api/tvl",
        "/api/tvl/series?window=7d&interval=1h",
        "/api/protocols/meteora_damm_v2/tvl",
        "/api/protocols/meteora_damm_v2/tvl/series?interval=1h",
        "/api/tvl/totals?window=7d",
        "/api/protocols/meteora_damm_v2/tvl/totals",
        "/api/pool-discoveries/totals?window=30d",
        "/api/protocols/meteora_damm_v2/pool-discoveries/totals",
        "/api/protocols/meteora_damm_v2/signals",
    ] {
        let (status, _, body) = get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    }
}

/// The control: each business route reaches its handler.
#[tokio::test]
async fn the_business_routes_are_mounted() {
    for uri in [
        "/api/pools",
        "/api/pools?limit=200",
        "/api/protocols/meteora_damm_v2/pools",
        "/api/tokens",
    ] {
        let (status, _, body) = get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    }
}

/// The control: both new routes reach their handlers, and answer an empty page before a reading.
#[tokio::test]
async fn the_locked_liquidity_routes_are_mounted() {
    for uri in [
        "/api/protocols/meteora_damm_v2/tvl/by-token",
        "/api/protocols/meteora_damm_v2/tvl/by-token?sort=locked&limit=200",
        "/api/protocols/meteora_damm_v2/vesting-unlocks",
        "/api/protocols/meteora_damm_v2/vesting-unlocks?window=30d&sort=amount&limit=5",
    ] {
        let (status, _, body) = get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        assert!(body.contains("\"items\":[]"), "{uri}: {body}");
    }
}
