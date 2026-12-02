use async_trait::async_trait;
use solana_pubkey::Pubkey;
use std::collections::HashMap;
use yog_core::domain::{TokenCursor, TokenEntry, TokenMetadata, TokenMetadataLookup};
use yog_core::{Page, RepositoryError, RepositoryResult};

pub(crate) struct MockMetadataRepo {
    by_mint: HashMap<Pubkey, TokenMetadata>,
    fail: bool,
}

impl MockMetadataRepo {
    pub(crate) fn with(entries: Vec<(Pubkey, TokenMetadata)>) -> Self {
        Self {
            by_mint: entries.into_iter().collect(),
            fail: false,
        }
    }
    pub(crate) fn empty() -> Self {
        Self {
            by_mint: HashMap::new(),
            fail: false,
        }
    }
    pub(crate) fn failing() -> Self {
        Self {
            by_mint: HashMap::new(),
            fail: true,
        }
    }
}

#[async_trait]
impl TokenMetadataLookup for MockMetadataRepo {
    async fn find_by_mint(&self, mint: &Pubkey) -> RepositoryResult<Option<TokenMetadata>> {
        if self.fail {
            return Err(RepositoryError::Integrity("metadata boom".into()));
        }
        Ok(self.by_mint.get(mint).cloned())
    }
    async fn find_by_mints(&self, mints: &[Pubkey]) -> RepositoryResult<Vec<TokenMetadata>> {
        if self.fail {
            return Err(RepositoryError::Integrity("metadata boom".into()));
        }
        Ok(mints
            .iter()
            .filter_map(|m| self.by_mint.get(m).cloned())
            .collect())
    }
    async fn list_entries(
        &self,
        _: Option<TokenCursor>,
        _: i64,
    ) -> RepositoryResult<Page<TokenEntry>> {
        Ok(Page::empty())
    }
}
