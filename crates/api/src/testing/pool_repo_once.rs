use super::take::take;
use async_trait::async_trait;
use solana_pubkey::Pubkey;
use std::sync::Mutex;
use yog_core::domain::{Pool, PoolCatalog, PoolCursor, PoolEntry, PoolScope, ProtocolPools};
use yog_core::{Page, RepositoryResult};

pub(crate) struct PoolRepoOnce {
    by_addresses: Mutex<Option<RepositoryResult<Vec<Pool>>>>,
}

impl PoolRepoOnce {
    /// Seeds `find_by_addresses`, unordered.
    pub(crate) fn with_pools(pools: Vec<Pool>) -> Self {
        Self {
            by_addresses: Mutex::new(Some(Ok(pools))),
        }
    }
}

#[async_trait]
impl PoolCatalog for PoolRepoOnce {
    async fn counts_by_protocol(&self) -> RepositoryResult<Vec<ProtocolPools>> {
        unreachable!("counts_by_protocol not used by SignalService")
    }
    async fn find_by_addresses(&self, _addrs: &[Pubkey]) -> RepositoryResult<Vec<Pool>> {
        take(&self.by_addresses)
    }
    async fn list_entries(
        &self,
        _: PoolScope,
        _: Option<PoolCursor>,
        _: i64,
    ) -> RepositoryResult<Page<PoolEntry>> {
        Ok(Page::empty())
    }
    async fn find_entry(&self, _: &Pubkey) -> RepositoryResult<Option<PoolEntry>> {
        Ok(None)
    }
}
