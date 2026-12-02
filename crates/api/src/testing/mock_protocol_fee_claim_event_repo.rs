use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::sync::Mutex;
use yog_core::domain::{
    EventCursor, EventScope, ProtocolFeeClaimEvent, ProtocolFeeClaimEventLookup,
};
use yog_core::{Page, RepositoryResult};

/// A `ProtocolFeeClaimEventLookup` answering an empty page, which records the start of each
/// window read.
#[derive(Default)]
pub(crate) struct MockProtocolFeeClaimEventRepo {
    pub(crate) windows_from: Mutex<Vec<DateTime<Utc>>>,
}

#[async_trait]
impl ProtocolFeeClaimEventLookup for MockProtocolFeeClaimEventRepo {
    async fn list_events(
        &self,
        _: EventScope,
        from: DateTime<Utc>,
        _: Option<EventCursor>,
        _: i64,
    ) -> RepositoryResult<Page<ProtocolFeeClaimEvent>> {
        self.windows_from.lock().unwrap().push(from);
        Ok(Page::empty())
    }
}
