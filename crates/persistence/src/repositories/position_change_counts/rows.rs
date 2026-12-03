use chrono::{DateTime, Utc};
use yog_core::{
    RepositoryError,
    domain::{PositionChangeCounts, ProtocolBucket},
};

use crate::repositories::helper::parse_protocol;

pub(super) struct PositionChangeBucketRow {
    pub(super) protocol: String,
    pub(super) bucket_from: DateTime<Utc>,
    pub(super) opened: i64,
    pub(super) vesting_locks: i64,
    pub(super) permanent_locks: i64,
    pub(super) splits: i64,
    pub(super) closed: i64,
}

impl TryFrom<PositionChangeBucketRow> for ProtocolBucket<PositionChangeCounts> {
    type Error = RepositoryError;

    fn try_from(row: PositionChangeBucketRow) -> Result<Self, Self::Error> {
        Ok(Self {
            protocol: parse_protocol(&row.protocol)?,
            from: row.bucket_from,
            value: PositionChangeCounts {
                opened: row.opened,
                vesting_locks: row.vesting_locks,
                permanent_locks: row.permanent_locks,
                splits: row.splits,
                closed: row.closed,
            },
        })
    }
}
