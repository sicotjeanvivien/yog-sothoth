use axum::http::StatusCode;

use crate::testing::{get, pk};

/// Mutation: an `hourly` or `daily` route kept, or a series taking a step it does not serve — 5
/// minutes over the frozen hours, 6 hours off a week, or a day over the TVL's hourly readings.
#[tokio::test]
async fn a_series_is_cut_by_its_interval_only() {
    let pool = pk(1);
    for uri in [
        "/api/swaps/hourly".to_owned(),
        "/api/swaps/daily".to_owned(),
        "/api/protocols/meteora_damm_v2/swaps/hourly".to_owned(),
        "/api/protocols/meteora_damm_v2/swaps/daily".to_owned(),
        format!("/api/pools/{pool}/swaps/hourly"),
        format!("/api/pools/{pool}/swaps/daily"),
        "/api/pool-creations/hourly".to_owned(),
        "/api/pool-creations/daily".to_owned(),
        "/api/protocols/meteora_damm_v2/pool-creations/hourly".to_owned(),
        "/api/protocols/meteora_damm_v2/pool-creations/daily".to_owned(),
        "/api/protocols/meteora_damm_v2/liquidity-moves/hourly".to_owned(),
        "/api/protocols/meteora_damm_v2/liquidity-moves/daily".to_owned(),
        "/api/protocols/meteora_damm_v2/rotation-runs/hourly".to_owned(),
        "/api/protocols/meteora_damm_v2/rotation-runs/daily".to_owned(),
        "/api/tvl/hourly".to_owned(),
        "/api/protocols/meteora_damm_v2/tvl/hourly".to_owned(),
    ] {
        let (status, _, _) = get(&uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
    }
    let pool_series = |query: &str| format!("/api/pools/{}/swaps/series?{query}", pk(1));
    for uri in [
        pool_series("interval=5m"),
        pool_series("window=1h&interval=1h"),
        "/api/protocols/meteora_damm_v2/liquidity-moves/series?interval=5m".to_owned(),
        "/api/protocols/meteora_damm_v2/rotation-runs/series?interval=5m".to_owned(),
        "/api/tvl/series?interval=1d".to_owned(),
        "/api/swaps/series?window=24h&interval=6h".to_owned(),
        "/api/swaps/series?window=30d&interval=6h".to_owned(),
    ] {
        let (status, content_type, _) = get(&uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(content_type, "application/problem+json", "{uri}");
    }
}

/// Mutation: a window read at another step than its own when the request names none, or a response
/// that does not say the step it serves; the swaps' coverage unit read off the window.
#[tokio::test]
async fn a_series_says_its_step_and_the_totals_their_unit() {
    for (uri, expected) in [
        ("/api/swaps/series?window=1h", "\"interval\":\"5m\""),
        ("/api/swaps/series?window=24h", "\"interval\":\"1h\""),
        ("/api/swaps/series?window=7d", "\"interval\":\"6h\""),
        ("/api/swaps/series?window=30d", "\"interval\":\"1d\""),
        (
            "/api/swaps/series?window=7d&interval=1h",
            "\"interval\":\"1h\"",
        ),
        (
            "/api/swaps/series?window=1h",
            "\"coverageUnit\":\"poolTranches\"",
        ),
        (
            "/api/swaps/series?window=7d",
            "\"coverageUnit\":\"poolHours\"",
        ),
        ("/api/swaps/totals?window=24h", "\"open\":false"),
        ("/api/swaps/totals?window=24h", "\"late\":false"),
        ("/api/swaps/series?window=7d", "\"opensAt\":null"),
        (
            "/api/protocols/meteora_damm_v2/rotation-runs/series",
            "\"splitSince\":null",
        ),
        ("/api/windows", "\"window\":\"30d\",\"from\":null"),
        ("/api/swaps/totals?window=24h", "\"total\":null"),
        ("/api/swaps/series?window=24h", "\"bucketTotals\":[]"),
        ("/api/tvl/totals?window=24h", "\"total\":null"),
        ("/api/pool-creations/totals?window=24h", "\"total\":null"),
        (
            "/api/liquidity-turnover/totals?window=24h",
            "\"total\":null",
        ),
        (
            "/api/protocols/meteora_damm_v2/liquidity-turnover/totals?window=1h",
            "\"coverageUnit\":\"poolTranches\"",
        ),
        ("/api/tvl/series?window=7d", "\"interval\":\"1h\""),
        (
            "/api/protocols/meteora_damm_v2/rotation-runs/series?window=7d",
            "\"interval\":\"6h\"",
        ),
        (
            "/api/swaps/totals?window=1h",
            "\"coverageUnit\":\"poolTranches\"",
        ),
        (
            "/api/swaps/totals?window=24h",
            "\"coverageUnit\":\"poolHours\"",
        ),
        (
            "/api/swaps/by-token?window=1h",
            "\"coverageUnit\":\"poolTranches\"",
        ),
    ] {
        let (status, _, body) = get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        assert!(body.contains(expected), "{uri}: {body}");
    }
}

/// Mutation: a series refusing a step that does not fit its window in words of its own.
#[tokio::test]
async fn one_error_is_one_message_on_every_series() {
    let pool = pk(1);
    let mut details = Vec::new();
    for path in [
        "/api/swaps/series".to_owned(),
        "/api/protocols/meteora_damm_v2/swaps/series".to_owned(),
        format!("/api/pools/{pool}/swaps/series"),
        "/api/pool-creations/series".to_owned(),
        "/api/protocols/meteora_damm_v2/pool-creations/series".to_owned(),
        "/api/protocols/meteora_damm_v2/liquidity-moves/series".to_owned(),
        "/api/protocols/meteora_damm_v2/rotation-runs/series".to_owned(),
        "/api/protocols/meteora_damm_v2/position-changes/series".to_owned(),
        "/api/protocols/meteora_damm_v2/position-fee-claims/series".to_owned(),
        "/api/protocols/meteora_damm_v2/reward-claims/series".to_owned(),
        "/api/protocols/meteora_damm_v2/position-first-deposits/series".to_owned(),
    ] {
        let (status, _, detail) = get(&format!("{path}?window=24h&interval=5m")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}");
        details.push(detail);
    }
    details.dedup();
    assert_eq!(details.len(), 1, "{details:?}");
}

/// Mutation: `1h` taken where it is not served — the TVL's series, the pools discovered, a list of
/// events — or refused by the TVL's totals, the moves or the runs; or a step that does not fit.
#[tokio::test]
async fn the_last_hour_and_its_step_are_refused_where_they_do_not_fit() {
    for uri in [
        "/api/tvl/series?window=1h",
        "/api/protocols/meteora_damm_v2/pool-discoveries/totals?window=1h",
        "/api/protocols/meteora_damm_v2/swaps?window=1h",
        "/api/protocols/meteora_damm_v2/liquidity-moves/series?window=1h&interval=1h",
        "/api/swaps/series?window=24h&interval=5m",
        "/api/swaps/series?window=1h&interval=1h",
        "/api/pool-creations/series?window=1h&interval=1d",
    ] {
        let (status, content_type, _) = get(uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(content_type, "application/problem+json", "{uri}");
    }
    for uri in [
        "/api/swaps/totals?window=1h&offset=1h",
        "/api/tvl/totals?window=1h",
        "/api/protocols/meteora_damm_v2/tvl/totals?window=1h",
        "/api/swaps/series?window=1h&interval=5m",
        "/api/swaps/series?window=7d&interval=1h",
        "/api/protocols/meteora_damm_v2/swaps/series?window=30d&interval=1d",
        "/api/pool-creations/totals?window=1h",
        "/api/pool-creations/series?window=1h&interval=5m",
        "/api/swaps/by-token?window=1h",
        "/api/protocols/meteora_damm_v2/rotation-runs/totals?window=1h",
        "/api/protocols/meteora_damm_v2/rotation-runs/series?window=1h&interval=5m",
        "/api/protocols/meteora_damm_v2/liquidity-moves/totals?window=1h",
        "/api/protocols/meteora_damm_v2/liquidity-moves/series?window=1h&interval=5m",
        "/api/protocols/meteora_damm_v2/liquidity-moves?window=1h",
        "/api/protocols/meteora_damm_v2/rotation-runs?window=1h",
        "/api/protocols/meteora_damm_v2/position-changes/totals?window=1h",
        "/api/protocols/meteora_damm_v2/position-changes/series?window=1h&interval=5m",
        "/api/protocols/meteora_damm_v2/position-fee-claims/totals?window=1h",
        "/api/protocols/meteora_damm_v2/position-fee-claims/series?window=1h&interval=5m",
        "/api/protocols/meteora_damm_v2/reward-claims/totals?window=1h",
        "/api/protocols/meteora_damm_v2/reward-claims/series?window=7d&interval=1h",
        "/api/protocols/meteora_damm_v2/position-first-deposits/totals?window=1h",
        "/api/protocols/meteora_damm_v2/position-first-deposits/series?window=1h&interval=5m",
        "/api/protocols/meteora_damm_v2/position-changes/series?window=30d&interval=1d",
    ] {
        let (status, _, body) = get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    }
}

/// Mutation: the protocol of the path read as a free string, or a window outside its list
/// taken — an unknown one answered empty.
#[tokio::test]
async fn an_unknown_protocol_or_window_is_refused_in_problem_details() {
    for uri in [
        "/api/protocols/meteora/swaps/totals",
        "/api/protocols/meteora/swaps/series?interval=1d",
        "/api/protocols/meteora/pool-creations/totals",
        "/api/protocols/meteora/liquidity-moves/series?interval=1h",
        "/api/protocols/meteora/position-changes/totals",
        "/api/protocols/meteora/position-first-deposits/totals",
        "/api/protocols/meteora/tvl",
        "/api/protocols/meteora/tvl/series?interval=1h",
        "/api/protocols/meteora/tvl/totals",
        "/api/protocols/meteora/pool-discoveries/totals",
        "/api/protocols/meteora/signals",
        "/api/swaps/totals?window=90d",
        "/api/tvl/series?window=90d&interval=1h",
        "/api/tvl/totals?window=90d",
    ] {
        let (status, content_type, _) = get(uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(content_type, "application/problem+json", "{uri}");
    }
}

/// Mutation: an order, a window or a protocol read as a free string — the TVL's `1h`, or a sort of
/// another list, answered.
#[tokio::test]
async fn an_unknown_order_window_or_protocol_is_refused() {
    for uri in [
        "/api/protocols/meteora_damm_v2/tvl/by-token?sort=volume",
        "/api/protocols/meteora_damm_v2/tvl/by-token?window=24h",
        "/api/protocols/meteora/tvl/by-token",
        "/api/protocols/meteora_damm_v2/vesting-unlocks?window=1h",
        "/api/protocols/meteora_damm_v2/vesting-unlocks?sort=tvl",
        "/api/protocols/meteora_damm_v2/vesting-unlocks?offset=1",
    ] {
        let (status, _, body) = get(uri).await;
        assert!(
            status == StatusCode::BAD_REQUEST || status == StatusCode::NOT_FOUND,
            "{uri}: {status} {body}"
        );
    }
}

/// Mutation: the creators read for a protocol whose births are not written — an empty page that
/// says no pool was created.
#[tokio::test]
async fn the_creators_are_refused_for_a_protocol_whose_births_are_not_written() {
    let (status, _, body) = get("/api/protocols/meteora_dlmm/pool-creations/by-creator").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(body.contains("measured for meteora_damm_v2 only"), "{body}");
    let (status, _, body) = get("/api/protocols/meteora_damm_v2/pool-creations/by-creator").await;
    assert_eq!(status, StatusCode::OK, "{body}");
}
