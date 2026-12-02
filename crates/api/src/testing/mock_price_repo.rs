use async_trait::async_trait;
use chrono::{DateTime, Utc};
use solana_pubkey::Pubkey;
use std::collections::HashMap;
use std::sync::Mutex;
use yog_core::domain::{TokenPrice, TokenPriceCursor, TokenPriceLookup};
use yog_core::{Page, RepositoryError, RepositoryResult};

pub(crate) struct MockPriceRepo {
    by_mint: HashMap<Pubkey, TokenPrice>,
    fail: bool,
    /// The start of each window `list_prices` was asked about.
    pub(crate) windows_from: Mutex<Vec<DateTime<Utc>>>,
}

impl MockPriceRepo {
    pub(crate) fn with(entries: Vec<(Pubkey, TokenPrice)>) -> Self {
        Self {
            by_mint: entries.into_iter().collect(),
            fail: false,
            windows_from: Mutex::new(vec![]),
        }
    }
    pub(crate) fn empty() -> Self {
        Self {
            by_mint: HashMap::new(),
            fail: false,
            windows_from: Mutex::new(vec![]),
        }
    }
    pub(crate) fn failing() -> Self {
        Self {
            by_mint: HashMap::new(),
            fail: true,
            windows_from: Mutex::new(vec![]),
        }
    }
}

#[async_trait]
impl TokenPriceLookup for MockPriceRepo {
    async fn find_latest_by_mint(&self, mint: &Pubkey) -> RepositoryResult<Option<TokenPrice>> {
        if self.fail {
            return Err(RepositoryError::Integrity("price boom".into()));
        }
        Ok(self.by_mint.get(mint).cloned())
    }
    async fn list_prices(
        &self,
        _: &Pubkey,
        from: DateTime<Utc>,
        _: Option<TokenPriceCursor>,
        _: i64,
    ) -> RepositoryResult<Page<TokenPrice>> {
        self.windows_from.lock().unwrap().push(from);
        Ok(Page::empty())
    }
}
