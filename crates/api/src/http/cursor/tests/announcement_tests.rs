use super::decode_announcement_cursor;
use crate::http::cursor::encode_cursor;
use crate::testing::ts;
use yog_core::Cursor;

/// Mutation: the status of the cursor dropped or not compared — a page of another status
/// followed, or the key read back as another.
#[test]
fn announcement_cursor_round_trip_and_status() {
    use yog_core::domain::{AnnouncementCursor, AnnouncementStatus};
    let cursor = AnnouncementCursor {
        status: Some(AnnouncementStatus::Open),
        starts_at: ts(1_700_000_000),
        id: 42,
    };

    let encoded = encode_cursor(&Cursor::Announcement(Box::new(cursor.clone()))).unwrap();

    assert_eq!(
        decode_announcement_cursor(&encoded, Some(AnnouncementStatus::Open)).unwrap(),
        cursor
    );
    assert!(decode_announcement_cursor(&encoded, None).is_err());
    assert!(decode_announcement_cursor(&encoded, Some(AnnouncementStatus::Closed)).is_err());
}
