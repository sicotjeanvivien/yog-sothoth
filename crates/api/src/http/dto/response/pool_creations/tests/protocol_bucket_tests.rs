use chrono::{TimeZone, Utc};
use rust_decimal::Decimal;
use serde_json::json;
use yog_core::domain::{
    MeteoraDammV2BirthLock, MeteoraDammV2PoolBirthLocks, PoolCreations, PoolCreationsPart,
    Protocol, ProtocolBucket,
};

use super::ProtocolPoolCreationsBucketResponse;

/// Mutation: a creations' bar without its count or its start.
#[test]
fn a_bucket_of_creations_says_its_pools() {
    let bucket = ProtocolPoolCreationsBucketResponse::from(ProtocolBucket {
        protocol: Protocol::MeteoraDammV2,
        from: Utc.with_ymd_and_hms(2026, 10, 25, 12, 0, 0).unwrap(),
        value: PoolCreations {
            pools: 7,
            protocol_part: None,
        },
    });

    assert_eq!(
        serde_json::to_value(bucket).unwrap(),
        json!({
            "protocol": Protocol::MeteoraDammV2.as_str(),
            "from": "2026-10-25T12:00:00Z",
            "pools": 7,
        })
    );
}

fn lock(pools: i64, share: Option<i64>, seconds: Option<i64>) -> MeteoraDammV2BirthLock {
    MeteoraDammV2BirthLock {
        pools,
        median_locked_share: share.map(|s| Decimal::new(s, 2)),
        median_vesting_seconds: seconds.map(Decimal::from),
    }
}

/// Mutation: a kind written under another's name, a median of another kind, or the block missing
/// from a DAMM v2 bucket.
#[test]
fn a_damm_v2_bucket_says_its_births_by_lock() {
    let locks = MeteoraDammV2PoolBirthLocks {
        none: lock(4, None, None),
        vesting: lock(3, Some(25), Some(86_400)),
        permanent: lock(2, Some(50), None),
        both: lock(1, Some(75), Some(3_600)),
    };
    let bucket = ProtocolPoolCreationsBucketResponse::from(ProtocolBucket {
        protocol: Protocol::MeteoraDammV2,
        from: Utc.with_ymd_and_hms(2026, 10, 25, 12, 0, 0).unwrap(),
        value: PoolCreations {
            pools: 10,
            protocol_part: Some(PoolCreationsPart::MeteoraDammV2(locks)),
        },
    });

    assert_eq!(
        serde_json::to_value(bucket).unwrap()["meteoraDammV2"],
        json!({
            "locks": {
                "none": { "pools": 4 },
                "vesting": {
                    "pools": 3, "medianLockedShare": "0.25", "medianVestingSeconds": "86400"
                },
                "permanent": { "pools": 2, "medianLockedShare": "0.50" },
                "both": {
                    "pools": 1, "medianLockedShare": "0.75", "medianVestingSeconds": "3600"
                },
            }
        })
    );
}
