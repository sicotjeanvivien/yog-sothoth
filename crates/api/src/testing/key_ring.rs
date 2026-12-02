use crate::application::KeyRing;
use async_trait::async_trait;
use std::sync::Arc;
use yog_core::RepositoryResult;
use yog_core::domain::{ActiveKey, ApiKeyLookup};

/// The same keys on every read.
struct FixedKeys(Vec<ActiveKey>);

#[async_trait]
impl ApiKeyLookup for FixedKeys {
    async fn active_keys(&self) -> RepositoryResult<Vec<ActiveKey>> {
        Ok(self.0.clone())
    }
}

/// A ring holding `keys`, rereading the same ones.
pub(crate) fn key_ring(keys: Vec<ActiveKey>) -> KeyRing {
    KeyRing::with_keys(Arc::new(FixedKeys(keys.clone())), keys)
}
