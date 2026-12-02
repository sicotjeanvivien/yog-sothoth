use super::recorded_read::InstantRead;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::sync::Mutex;
use yog_core::RepositoryResult;
use yog_core::domain::{Protocol, ProtocolTvl, ProtocolTvlChange, ProtocolTvlLookup, Window};

/// A `ProtocolTvlLookup` answering `latest` to `list_latest` and nothing else; it records each read.
#[derive(Default)]
pub(crate) struct MockProtocolTvlRepo {
    pub(crate) latest: Vec<ProtocolTvl>,
    pub(crate) instants: Mutex<Vec<InstantRead>>,
    pub(crate) windows: Mutex<Vec<Window>>,
}

#[async_trait]
impl ProtocolTvlLookup for MockProtocolTvlRepo {
    async fn list_latest(
        &self,
        last: DateTime<Utc>,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolTvl>> {
        self.instants.lock().unwrap().push(("tvl", last, protocol));
        Ok(self.latest.clone())
    }
    async fn list_hourly(
        &self,
        first: DateTime<Utc>,
        _: DateTime<Utc>,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolTvl>> {
        self.instants
            .lock()
            .unwrap()
            .push(("tvl_hourly", first, protocol));
        Ok(vec![])
    }
    async fn list_changes(
        &self,
        last: DateTime<Utc>,
        window: Window,
        protocol: Option<Protocol>,
    ) -> RepositoryResult<Vec<ProtocolTvlChange>> {
        self.windows.lock().unwrap().push(window);
        self.instants
            .lock()
            .unwrap()
            .push(("tvl_changes", last, protocol));
        Ok(vec![])
    }
}
