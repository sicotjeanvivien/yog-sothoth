use async_trait::async_trait;
use std::sync::Arc;
use yog_core::RepositoryResult;
use yog_core::domain::{FrozenHours, ProtocolActivityLookup, WrittenTranches};

/// A `ProtocolActivityLookup` that answers `frozen` and `tranches` every time.
pub(crate) struct MockProtocolActivityRepo {
    frozen: Option<FrozenHours>,
    tranches: Option<WrittenTranches>,
}

impl MockProtocolActivityRepo {
    pub(crate) fn new(frozen: Option<FrozenHours>) -> Self {
        Self {
            frozen,
            tranches: None,
        }
    }

    pub(crate) fn with_tranches(tranches: WrittenTranches) -> Self {
        Self {
            frozen: None,
            tranches: Some(tranches),
        }
    }

    /// Frozen hours and written tranches both: the frozen windows and the last hour.
    pub(crate) fn with_hours_and_tranches(frozen: FrozenHours, tranches: WrittenTranches) -> Self {
        Self {
            frozen: Some(frozen),
            tranches: Some(tranches),
        }
    }
}

#[async_trait]
impl ProtocolActivityLookup for MockProtocolActivityRepo {
    async fn frozen_hours(&self) -> RepositoryResult<Option<FrozenHours>> {
        Ok(self.frozen)
    }
    async fn written_tranches(&self) -> RepositoryResult<Option<WrittenTranches>> {
        Ok(self.tranches)
    }
}

/// The frozen hours `frozen` answers, the only read the produced-resource services make of it.
pub(crate) fn frozen_hours_repo(frozen: Option<FrozenHours>) -> Arc<MockProtocolActivityRepo> {
    Arc::new(MockProtocolActivityRepo::new(frozen))
}
