use async_trait::async_trait;
use solana_pubkey::Pubkey;
use std::sync::Mutex;
use yog_core::RepositoryResult;
use yog_core::domain::{MeteoraDammV2PoolProperties, MeteoraDammV2PoolPropertiesLookup};

/// A DAMM v2 satellite that knows `properties` and records each pool read.
#[derive(Default)]
pub(crate) struct MockDammV2PropertiesRepo {
    pub(crate) properties: Vec<MeteoraDammV2PoolProperties>,
    pub(crate) reads: Mutex<Vec<Pubkey>>,
}

#[async_trait]
impl MeteoraDammV2PoolPropertiesLookup for MockDammV2PropertiesRepo {
    async fn find_by_pool(
        &self,
        pool_address: &Pubkey,
    ) -> RepositoryResult<Option<MeteoraDammV2PoolProperties>> {
        self.reads.lock().unwrap().push(*pool_address);
        Ok(self
            .properties
            .iter()
            .find(|p| p.pool_address == *pool_address)
            .cloned())
    }
}
