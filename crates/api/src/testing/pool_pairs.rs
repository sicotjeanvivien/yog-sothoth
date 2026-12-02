use super::mock_metadata_repo::MockMetadataRepo;
use crate::application::PoolPairs;
use async_trait::async_trait;
use solana_pubkey::Pubkey;
use std::sync::Arc;
use yog_core::domain::{Pool, PoolCatalog, PoolCursor, PoolEntry, PoolScope, ProtocolPools};
use yog_core::{Page, RepositoryResult};

/// A `PoolCatalog` that knows `pools` and answers every batch of addresses.
pub(crate) struct MockPoolCatalog {
    pools: Vec<Pool>,
}

#[async_trait]
impl PoolCatalog for MockPoolCatalog {
    async fn counts_by_protocol(&self) -> RepositoryResult<Vec<ProtocolPools>> {
        unreachable!("counts_by_protocol not used by PoolPairs")
    }
    async fn find_by_addresses(&self, addrs: &[Pubkey]) -> RepositoryResult<Vec<Pool>> {
        Ok(self
            .pools
            .iter()
            .filter(|p| addrs.contains(&p.pool_address))
            .cloned()
            .collect())
    }
    async fn list_entries(
        &self,
        _: PoolScope,
        _: Option<PoolCursor>,
        _: i64,
    ) -> RepositoryResult<Page<PoolEntry>> {
        unreachable!("list_entries not used by PoolPairs")
    }
    async fn find_entry(&self, _: &Pubkey) -> RepositoryResult<Option<PoolEntry>> {
        unreachable!("find_entry not used by PoolPairs")
    }
}

/// The pairs of `pools`, their tokens in `metadata`.
pub(crate) fn pool_pairs(pools: Vec<Pool>, metadata: MockMetadataRepo) -> Arc<PoolPairs> {
    Arc::new(PoolPairs::new(
        Arc::new(MockPoolCatalog { pools }),
        Arc::new(metadata),
    ))
}

/// Pairs that know no pool: every item comes unresolved.
pub(crate) fn no_pairs() -> Arc<PoolPairs> {
    pool_pairs(Vec::new(), MockMetadataRepo::empty())
}
