use super::take::take;
use async_trait::async_trait;
use solana_pubkey::Pubkey;
use std::sync::Mutex;
use yog_core::domain::{Pool, PoolCatalog, PoolCursor, PoolEntry, PoolScope, ProtocolPools};
use yog_core::{Page, RepositoryError, RepositoryResult};

/// A `PoolCatalog` for `ProtocolCatalogService`: only the counts by protocol answer.
pub(crate) struct PoolCountsRepo {
    by_protocol: Mutex<Option<RepositoryResult<Vec<ProtocolPools>>>>,
}

impl PoolCountsRepo {
    pub(crate) fn by_protocol(counts: Vec<ProtocolPools>) -> Self {
        Self {
            by_protocol: Mutex::new(Some(Ok(counts))),
        }
    }
    pub(crate) fn failing() -> Self {
        Self {
            by_protocol: Mutex::new(Some(Err(RepositoryError::Integrity("counts boom".into())))),
        }
    }
}

#[async_trait]
impl PoolCatalog for PoolCountsRepo {
    async fn counts_by_protocol(&self) -> RepositoryResult<Vec<ProtocolPools>> {
        take(&self.by_protocol)
    }
    async fn find_by_addresses(&self, _addrs: &[Pubkey]) -> RepositoryResult<Vec<Pool>> {
        unreachable!("find_by_addresses not used by ProtocolCatalogService")
    }
    async fn list_entries(
        &self,
        _: PoolScope,
        _: Option<PoolCursor>,
        _: i64,
    ) -> RepositoryResult<Page<PoolEntry>> {
        unreachable!("list_entries not used by ProtocolCatalogService")
    }
    async fn find_entry(&self, _: &Pubkey) -> RepositoryResult<Option<PoolEntry>> {
        unreachable!("find_entry not used by ProtocolCatalogService")
    }
}
