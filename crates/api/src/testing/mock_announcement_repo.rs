use super::ts::ts;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use yog_core::domain::{
    Announcement, AnnouncementCursor, AnnouncementEntry, AnnouncementKind, AnnouncementLookup,
    AnnouncementSeverity, AnnouncementStatus,
};
use yog_core::{Page, RepositoryResult};

/// An `AnnouncementLookup` that holds no announcement of its own.
pub(crate) struct MockAnnouncementRepo;

#[async_trait]
impl AnnouncementLookup for MockAnnouncementRepo {
    /// One announcement of the status asked for, none without one: the status echoed back.
    async fn list_entries(
        &self,
        status: Option<AnnouncementStatus>,
        _: DateTime<Utc>,
        _: Option<AnnouncementCursor>,
        _: i64,
    ) -> RepositoryResult<Page<AnnouncementEntry>> {
        let Some(status) = status else {
            return Ok(Page::empty());
        };
        Ok(Page {
            items: vec![AnnouncementEntry {
                announcement: Announcement {
                    id: 1,
                    kind: AnnouncementKind::Release,
                    severity: AnnouncementSeverity::Info,
                    message: "m".to_owned(),
                    link_url: None,
                    starts_at: ts(1_000),
                    ends_at: None,
                },
                status,
            }],
            ..Page::empty()
        })
    }
}
