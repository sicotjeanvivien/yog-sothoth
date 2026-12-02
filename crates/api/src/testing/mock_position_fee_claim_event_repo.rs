use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::sync::Mutex;
use yog_core::domain::{
    EventCursor, EventScope, PositionFeeClaimEvent, PositionFeeClaimEventLookup,
};
use yog_core::{Page, RepositoryResult};

/// A `PositionFeeClaimEventLookup` answering an empty page, which records the start of each
/// window read.
#[derive(Default)]
pub(crate) struct MockPositionFeeClaimEventRepo {
    pub(crate) windows_from: Mutex<Vec<DateTime<Utc>>>,
}

#[async_trait]
impl PositionFeeClaimEventLookup for MockPositionFeeClaimEventRepo {
    async fn list_events(
        &self,
        _: EventScope,
        from: DateTime<Utc>,
        _: Option<EventCursor>,
        _: i64,
    ) -> RepositoryResult<Page<PositionFeeClaimEvent>> {
        self.windows_from.lock().unwrap().push(from);
        Ok(Page::empty())
    }
}
