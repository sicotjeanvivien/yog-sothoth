use super::recorded_read::InstantRead;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::sync::Mutex;
use yog_core::RepositoryResult;
use yog_core::domain::{DiscoveredTvlLookup, Protocol, ProtocolDiscoveredTvl, Window};

/// A `DiscoveredTvlLookup` that answers nothing and records the instant and the scope of each
/// read.
#[derive(Default)]
pub(crate) struct MockDiscoveredTvlRepo {
    pub(crate) instants: Mutex<Vec<InstantRead>>,
}

#[async_trait]
impl DiscoveredTvlLookup for MockDiscoveredTvlRepo {
    async fn list_totals(
        &self,
        last: DateTime<Utc>,
        _: Window,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolDiscoveredTvl>> {
        self.instants
            .lock()
            .unwrap()
            .push(("discoveries", last, protocol));
        Ok(vec![])
    }
}
