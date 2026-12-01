//! Request DTO for `GET /api/announcements`.

mod announcements_params;
mod status_param;

use yog_core::domain::{AnnouncementCursor, AnnouncementStatus};

use crate::http::{cursor::decode_announcement_cursor, error::ApiError};

pub(crate) use announcements_params::AnnouncementsParams;

#[derive(Debug)]
pub(crate) struct ListAnnouncementsRequest {
    pub(crate) status: Option<AnnouncementStatus>,
    pub(crate) cursor: Option<AnnouncementCursor>,
    pub(crate) limit: i64,
}

impl ListAnnouncementsRequest {
    pub(crate) fn parse(params: AnnouncementsParams) -> Result<Self, ApiError> {
        super::validate_limit(params.limit)?;
        let status = params.status.map(Into::into);
        let cursor = params
            .cursor
            .as_deref()
            .map(|raw| {
                super::non_empty("cursor", raw)
                    .and_then(|raw| decode_announcement_cursor(raw, status))
            })
            .transpose()?;
        Ok(Self {
            status,
            cursor,
            limit: params.limit,
        })
    }
}

#[cfg(test)]
#[path = "tests/announcements_tests.rs"]
mod tests;
