use std::sync::Arc;

use axum::http::{Method, StatusCode};
use chrono::{TimeDelta, Utc};
use yog_core::domain::FrozenHours;

use crate::application::{PoolService, SwapActivityService};
use crate::testing::{
    MockDammV2PropertiesRepo, MockSwapActivityRepo, MockTokenActivityRepo, PoolRepoOnce, app_state,
    call_on, frozen_hours_repo, get, make_frozen_hours, make_pool, pk,
};

/// Mutation: no margin past the widest window — a next page read moments after its first,
/// whose window then started a little more than a day ago, refused.
#[tokio::test]
async fn a_next_page_of_the_day_is_served() {
    use yog_core::{
        Cursor,
        domain::{EventCursor, EventScope},
    };
    let next = crate::http::cursor::encode_cursor(&Cursor::SwapEvent(Box::new(EventCursor {
        scope: EventScope::All,
        from: chrono::Utc::now() - chrono::Duration::hours(24) - chrono::Duration::minutes(1),
        at: chrono::Utc::now() - chrono::Duration::hours(1),
        signature: solana_signature::Signature::from([1; 64]),
        event_index: 0,
    })))
    .unwrap();

    let (status, _, detail) = get(&format!("/api/swaps?cursor={next}")).await;

    assert_eq!(status, StatusCode::OK, "{detail}");
}

/// Mutation: a swaps list typed wider than it reads — `7d` at the root, `30d` under a pool, served.
#[tokio::test]
async fn a_window_refused_names_the_ones_the_list_serves() {
    let (status, _, at_root) = get("/api/swaps?window=7d").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _, under_pool) = get(&format!("/api/pools/{}/swaps?window=30d", pk(1))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    assert!(at_root.ends_with("expected `24h`"), "{at_root}");
    assert!(
        under_pool.ends_with("expected `24h` or `7d`"),
        "{under_pool}"
    );
}

/// Mutation: the handler not passing `offset` on — a healthy previous window said late, every read.
#[tokio::test]
async fn an_offset_read_is_not_late_for_being_moved_back() {
    let now = Utc::now();
    let mut state = app_state();
    state.swap_activity_service = Arc::new(SwapActivityService::new(
        frozen_hours_repo(Some(FrozenHours {
            first: now - TimeDelta::days(10),
            last_frozen: now - TimeDelta::hours(2),
        })),
        Arc::new(MockSwapActivityRepo::default()),
        Arc::new(MockTokenActivityRepo::default()),
    ));

    let uri = "/api/swaps/totals?window=24h&offset=24h";
    let (status, _, body) = call_on(state, Method::GET, uri).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("\"late\":false"), "{body}");
}

/// Mutation: a pool's route calling another read, or refusing a known pool.
#[tokio::test]
async fn a_known_pools_totals_and_series_are_served() {
    for (query, read) in [
        ("totals?window=7d", "pool_swap_totals"),
        ("series?window=7d&interval=1h", "pool_swap_hourly"),
    ] {
        let repo = Arc::new(MockSwapActivityRepo::default());
        let mut state = app_state();
        state.pool_service = Arc::new(PoolService::new(
            Arc::new(PoolRepoOnce::with_pools(vec![make_pool(
                pk(1),
                pk(2),
                pk(3),
            )])),
            Arc::new(MockDammV2PropertiesRepo::default()),
        ));
        state.swap_activity_service = Arc::new(SwapActivityService::new(
            frozen_hours_repo(Some(make_frozen_hours())),
            repo.clone(),
            Arc::new(MockTokenActivityRepo::default()),
        ));

        let uri = format!("/api/pools/{}/swaps/{query}", pk(1));
        let (status, _, body) = call_on(state, Method::GET, &uri).await;

        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        let reads = repo.reads.lock().unwrap();
        assert_eq!(
            reads.iter().map(|r| r.0).collect::<Vec<_>>(),
            [read],
            "{uri}"
        );
    }
}

/// Mutation: the cursor decoded without the request's window — a page of another ranking followed —
/// or refused, or dropped, under its own.
#[tokio::test]
async fn a_token_cursor_is_followed_under_its_window_only() {
    use yog_core::{
        Cursor,
        domain::{TokenActivityCursor, Window},
    };
    let now = Utc::now();
    let cursor = TokenActivityCursor {
        window: Window::Week,
        last_hour: now - TimeDelta::hours(2),
        volume_usd: rust_decimal::Decimal::ONE,
        mint: pk(1),
    };
    let week = crate::http::cursor::encode_cursor(&Cursor::TokenActivity(cursor.clone())).unwrap();

    for window in ["30d", "24h", "1h"] {
        let uri = format!("/api/swaps/by-token?window={window}&cursor={week}");
        let (status, content_type, detail) = get(&uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}: {detail}");
        assert_eq!(content_type, "application/problem+json", "{uri}");
        assert!(detail.contains("taken in another list"), "{uri}: {detail}");
    }
    let tokens = Arc::new(MockTokenActivityRepo {
        ranked_at: Some(cursor.last_hour),
        ..MockTokenActivityRepo::default()
    });
    let mut state = app_state();
    state.swap_activity_service = Arc::new(SwapActivityService::new(
        frozen_hours_repo(Some(FrozenHours {
            first: now - TimeDelta::days(40),
            last_frozen: cursor.last_hour,
        })),
        Arc::new(MockSwapActivityRepo::default()),
        tokens.clone(),
    ));
    let uri = format!("/api/swaps/by-token?window=7d&cursor={week}");
    let (status, _, body) = call_on(state, Method::GET, &uri).await;
    assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    assert_eq!(*tokens.cursors.lock().unwrap(), [Some(cursor)]);
}
