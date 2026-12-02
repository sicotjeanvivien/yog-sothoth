use super::take::take;
use async_trait::async_trait;
use std::sync::Mutex;
use yog_core::domain::{SignalCursor, SignalFeed, SignalFilter, SignalRecord};
use yog_core::{Page, PageDirection, PagePosition, RepositoryError, RepositoryResult};

pub(crate) struct MockSignalRepo {
    list: Mutex<Option<RepositoryResult<Page<SignalRecord>>>>,
    live_tip: Mutex<Option<RepositoryResult<Option<i64>>>>,
    live_after: Mutex<Option<RepositoryResult<Vec<SignalRecord>>>>,
    /// The filter of each `list`.
    pub(crate) filters: Mutex<Vec<SignalFilter>>,
}

impl MockSignalRepo {
    pub(crate) fn with_page(page: Page<SignalRecord>) -> Self {
        Self {
            list: Mutex::new(Some(Ok(page))),
            live_tip: Mutex::new(None),
            live_after: Mutex::new(None),
            filters: Mutex::new(vec![]),
        }
    }
    pub(crate) fn empty() -> Self {
        Self::with_page(Page::empty())
    }
    pub(crate) fn failing() -> Self {
        Self {
            list: Mutex::new(Some(Err(RepositoryError::Integrity("signal boom".into())))),
            live_tip: Mutex::new(None),
            live_after: Mutex::new(None),
            filters: Mutex::new(vec![]),
        }
    }
    /// Seed the live lens (poller tests): what `live_tip` and `live_after` will yield, once each.
    pub(crate) fn feed(
        live_tip: RepositoryResult<Option<i64>>,
        live_after: RepositoryResult<Vec<SignalRecord>>,
    ) -> Self {
        Self {
            list: Mutex::new(None),
            live_tip: Mutex::new(Some(live_tip)),
            live_after: Mutex::new(Some(live_after)),
            filters: Mutex::new(vec![]),
        }
    }
}

#[async_trait]
impl SignalFeed for MockSignalRepo {
    async fn list(
        &self,
        filter: SignalFilter,
        _cursor: Option<SignalCursor>,
        _direction: PageDirection,
        _position: Option<PagePosition>,
        _limit: i64,
    ) -> RepositoryResult<Page<SignalRecord>> {
        self.filters.lock().unwrap().push(filter);
        take(&self.list)
    }
    async fn live_tip(&self, _lookback: chrono::Duration) -> RepositoryResult<Option<i64>> {
        take(&self.live_tip)
    }
    async fn live_after(
        &self,
        _after_id: i64,
        _lookback: chrono::Duration,
        _limit: i64,
    ) -> RepositoryResult<Vec<SignalRecord>> {
        take(&self.live_after)
    }
}
