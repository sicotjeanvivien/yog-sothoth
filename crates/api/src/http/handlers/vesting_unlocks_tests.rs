use axum::http::StatusCode;

use crate::testing::get;

/// Mutation: a cursor decoded without its reading, its window or its order — a page of another
/// list followed, or one past its window.
#[tokio::test]
async fn a_cursor_of_another_list_or_past_its_window_is_refused() {
    use yog_core::{
        Cursor,
        domain::{Protocol, VestingUnlockCursor, VestingUnlockOrder, Window},
    };
    let now = chrono::Utc::now();
    let encode = |order, window, ahead| {
        crate::http::cursor::encode_cursor(&Cursor::VestingUnlock(Box::new(VestingUnlockCursor {
            protocol: Protocol::MeteoraDammV2,
            as_of: now,
            window,
            order,
            amount_usd: None,
            unlocks_at: now + ahead,
            pool_address: crate::testing::pk(1),
            position: crate::testing::pk(2),
        })))
        .unwrap()
    };
    let week = encode(
        VestingUnlockOrder::Time,
        Window::Week,
        chrono::Duration::days(1),
    );
    let past = encode(
        VestingUnlockOrder::Time,
        Window::Day,
        chrono::Duration::days(2),
    );
    for uri in [
        format!(
            "/api/protocols/meteora_damm_v2/vesting-unlocks?window=7d&sort=amount&cursor={week}"
        ),
        format!("/api/protocols/meteora_damm_v2/vesting-unlocks?window=24h&cursor={week}"),
        format!("/api/protocols/meteora_damm_v2/vesting-unlocks?window=24h&cursor={past}"),
        // Valid for its list, but no reading holds it: expired.
        format!("/api/protocols/meteora_damm_v2/vesting-unlocks?window=7d&cursor={week}"),
    ] {
        let (status, _, body) = get(&uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}: {body}");
    }
}
