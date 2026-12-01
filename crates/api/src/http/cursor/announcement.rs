use serde::{Deserialize, Serialize};
use yog_core::domain::{AnnouncementCursor, AnnouncementStatus};

use super::{decode_b64_json, encode_b64_json, parse_rfc3339};
use crate::http::error::ApiError;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AnnouncementCursorWire {
    status: Option<String>,
    starts_at: String,
    id: i64,
}

pub(super) fn encode_announcement_cursor(c: &AnnouncementCursor) -> Result<String, ApiError> {
    encode_b64_json(&AnnouncementCursorWire {
        status: c.status.map(|s| s.as_str().to_owned()),
        starts_at: c.starts_at.to_rfc3339(),
        id: c.id,
    })
}

/// A cursor of the announcements of `status`; one taken under another status is refused.
pub(crate) fn decode_announcement_cursor(
    raw: &str,
    status: Option<AnnouncementStatus>,
) -> Result<AnnouncementCursor, ApiError> {
    let wire: AnnouncementCursorWire = decode_b64_json(raw)?;
    if wire.status.as_deref() != status.map(|s| s.as_str()) {
        return Err(ApiError::BadRequest(
            "invalid cursor: taken under another status".to_string(),
        ));
    }
    Ok(AnnouncementCursor {
        status,
        starts_at: parse_rfc3339(&wire.starts_at)?,
        id: wire.id,
    })
}

#[cfg(test)]
#[path = "tests/announcement_tests.rs"]
mod tests;
