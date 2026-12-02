use async_trait::async_trait;
use solana_pubkey::Pubkey;
use yog_core::domain::{Pool, PoolCatalog, PoolCursor, PoolEntry, PoolScope, ProtocolPools};
use yog_core::{Page, RepositoryResult};

/// A `PoolCatalog` for `PoolService::get_pool`: it knows `entries` and answers them by address.
#[derive(Default)]
pub(crate) struct MockPoolEntriesRepo {
    pub(crate) entries: Vec<PoolEntry>,
}

#[async_trait]
impl PoolCatalog for MockPoolEntriesRepo {
    async fn counts_by_protocol(&self) -> RepositoryResult<Vec<ProtocolPools>> {
        unreachable!("counts_by_protocol not used by PoolService")
    }
    async fn find_by_addresses(&self, _: &[Pubkey]) -> RepositoryResult<Vec<Pool>> {
        unreachable!("find_by_addresses not used by PoolService::get_pool")
    }
    async fn list_entries(
        &self,
        _: PoolScope,
        _: Option<PoolCursor>,
        _: i64,
    ) -> RepositoryResult<Page<PoolEntry>> {
        unreachable!("list_entries not used by PoolService::get_pool")
    }
    async fn find_entry(&self, address: &Pubkey) -> RepositoryResult<Option<PoolEntry>> {
        Ok(self
            .entries
            .iter()
            .find(|entry| entry.pool.pool_address == *address)
            .cloned())
    }
}
