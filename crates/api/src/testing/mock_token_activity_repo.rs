use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::sync::Mutex;
use yog_core::domain::{
    TokenActivity, TokenActivityCursor, TokenActivityFeed, TokenActivityPage, TranchePeriod, Window,
};
use yog_core::{Page, RepositoryResult};

/// A `TokenActivityFeed` ranked at `ranked_at`, `None` before a ranking: `list` serves `items`,
/// `list_in_tranches` an empty page. It records each read, and each cursor `list` is given.
#[derive(Default)]
pub(crate) struct MockTokenActivityRepo {
    pub(crate) ranked_at: Option<DateTime<Utc>>,
    pub(crate) items: Vec<TokenActivity>,
    pub(crate) reads: Mutex<Vec<Window>>,
    pub(crate) cursors: Mutex<Vec<Option<TokenActivityCursor>>>,
    pub(crate) tranche_reads: Mutex<Vec<TranchePeriod>>,
}

#[async_trait]
impl TokenActivityFeed for MockTokenActivityRepo {
    async fn list(
        &self,
        window: Window,
        cursor: Option<TokenActivityCursor>,
        _limit: i64,
    ) -> RepositoryResult<Option<TokenActivityPage>> {
        self.reads.lock().unwrap().push(window);
        self.cursors.lock().unwrap().push(cursor);
        Ok(self.ranked_at.map(|last_hour| TokenActivityPage {
            last_hour,
            page: Page {
                items: self.items.clone(),
                ..Page::empty()
            },
        }))
    }
    async fn list_in_tranches(
        &self,
        period: &TranchePeriod,
        _cursor: Option<TokenActivityCursor>,
        _limit: i64,
    ) -> RepositoryResult<TokenActivityPage> {
        self.tranche_reads.lock().unwrap().push(*period);
        Ok(TokenActivityPage {
            last_hour: period.as_of,
            page: Page::empty(),
        })
    }
}
