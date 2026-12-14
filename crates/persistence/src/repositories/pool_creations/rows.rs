use chrono::{DateTime, Utc};
use sqlx::types::BigDecimal;
use yog_core::{
    RepositoryError, RepositoryResult,
    domain::{
        CreatorBirths, MeteoraDammV2BirthLock, MeteoraDammV2PoolBirthLocks, PoolCreations,
        ProtocolBucket, ProtocolPoolCreations,
    },
};

use crate::repositories::helper::{
    convert_bigdecimal_to_decimal, convert_string_to_pubkey, parse_bucket_from, parse_protocol,
};

pub(super) struct PoolCreationsRow {
    pub(super) protocol: String,
    pub(super) bucket_from: Option<DateTime<Utc>>,
    pub(super) pools: i64,
}

impl TryFrom<PoolCreationsRow> for ProtocolPoolCreations {
    type Error = RepositoryError;

    fn try_from(row: PoolCreationsRow) -> Result<Self, Self::Error> {
        Ok(ProtocolPoolCreations {
            protocol: parse_protocol(&row.protocol)?,
            pools: row.pools,
            protocol_part: None,
        })
    }
}

impl TryFrom<PoolCreationsRow> for ProtocolBucket<PoolCreations> {
    type Error = RepositoryError;

    fn try_from(row: PoolCreationsRow) -> Result<Self, Self::Error> {
        Ok(ProtocolBucket {
            protocol: parse_protocol(&row.protocol)?,
            from: parse_bucket_from(row.bucket_from)?,
            value: PoolCreations {
                pools: row.pools,
                protocol_part: None,
            },
        })
    }
}

/// The DAMM v2 pools born in one bucket, by lock at birth.
pub(super) struct BirthLocksRow {
    pub(super) bucket_from: DateTime<Utc>,
    pub(super) none_pools: i64,
    pub(super) vesting_pools: i64,
    pub(super) vesting_share: Option<BigDecimal>,
    pub(super) vesting_seconds: Option<BigDecimal>,
    pub(super) permanent_pools: i64,
    pub(super) permanent_share: Option<BigDecimal>,
    pub(super) both_pools: i64,
    pub(super) both_share: Option<BigDecimal>,
    pub(super) both_seconds: Option<BigDecimal>,
}

impl BirthLocksRow {
    pub(super) fn into_locks(self) -> RepositoryResult<MeteoraDammV2PoolBirthLocks> {
        let median = |v: Option<BigDecimal>, field: &str| {
            v.map(|v| convert_bigdecimal_to_decimal(v, field).map(|d| d.normalize()))
                .transpose()
        };
        Ok(MeteoraDammV2PoolBirthLocks {
            none: MeteoraDammV2BirthLock {
                pools: self.none_pools,
                median_locked_share: None,
                median_vesting_seconds: None,
            },
            vesting: MeteoraDammV2BirthLock {
                pools: self.vesting_pools,
                median_locked_share: median(self.vesting_share, "vesting_share")?,
                median_vesting_seconds: median(self.vesting_seconds, "vesting_seconds")?,
            },
            permanent: MeteoraDammV2BirthLock {
                pools: self.permanent_pools,
                median_locked_share: median(self.permanent_share, "permanent_share")?,
                median_vesting_seconds: None,
            },
            both: MeteoraDammV2BirthLock {
                pools: self.both_pools,
                median_locked_share: median(self.both_share, "both_share")?,
                median_vesting_seconds: median(self.both_seconds, "both_seconds")?,
            },
        })
    }
}

pub(super) struct CreatorBirthsRow {
    pub(super) creator: String,
    pub(super) pools: i64,
    pub(super) none: i64,
    pub(super) vesting: i64,
    pub(super) permanent: i64,
    pub(super) both: i64,
}

impl TryFrom<CreatorBirthsRow> for CreatorBirths {
    type Error = RepositoryError;

    fn try_from(row: CreatorBirthsRow) -> Result<Self, Self::Error> {
        Ok(CreatorBirths {
            creator: convert_string_to_pubkey(row.creator, "creator")?,
            pools: row.pools,
            none: row.none,
            vesting: row.vesting,
            permanent: row.permanent,
            both: row.both,
        })
    }
}
