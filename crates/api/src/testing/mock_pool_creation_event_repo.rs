use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::sync::Mutex;
use yog_core::domain::{EventCursor, PoolCreationEvent, PoolCreationEventLookup, Protocol};
use yog_core::{Page, RepositoryResult};

/// A `PoolCreationEventLookup` answering an empty page, which records the start of each
/// window read.
#[derive(Default)]
pub(crate) struct MockPoolCreationEventRepo {
    pub(crate) windows_from: Mutex<Vec<DateTime<Utc>>>,
}

#[async_trait]
impl PoolCreationEventLookup for MockPoolCreationEventRepo {
    async fn list_events(
        &self,
        _: Option<Protocol>,
        from: DateTime<Utc>,
        _: Option<EventCursor>,
        _: i64,
    ) -> RepositoryResult<Page<PoolCreationEvent>> {
        self.windows_from.lock().unwrap().push(from);
        Ok(Page::empty())
    }
}
