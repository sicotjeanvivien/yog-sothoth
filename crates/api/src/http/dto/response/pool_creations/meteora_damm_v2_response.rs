use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{MeteoraDammV2BirthLock, MeteoraDammV2PoolBirthLocks, PoolCreationsPart};

use crate::http::dto::schema::{Count, SignedDecimal, UnsignedDecimal};

/// What a DAMM v2 row says beyond every protocol's: its pools born, by the lock their creation
/// transaction put on their starting liquidity; the four `pools` sum to the row's.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::pool_creations) struct PoolCreationsMeteoraDammV2Response {
    locks: PoolBirthLocksResponse,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct PoolBirthLocksResponse {
    none: NoLockResponse,
    vesting: VestingLockResponse,
    permanent: PermanentLockResponse,
    /// A vesting and a permanent lock in the same transaction.
    both: VestingLockResponse,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct NoLockResponse {
    #[schema(value_type = Count)]
    pools: i64,
}

/// The medians are over the pools that have them, `null` without one.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct PermanentLockResponse {
    #[schema(value_type = Count)]
    pools: i64,
    /// The liquidity locked over the liquidity its creation transaction put in, removals aside.
    #[schema(value_type = Option<UnsignedDecimal>)]
    median_locked_share: Option<Decimal>,
}

/// The medians are over the pools that have them: a slot-counted vesting has no duration.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct VestingLockResponse {
    #[schema(value_type = Count)]
    pools: i64,
    /// The liquidity locked over the liquidity its creation transaction put in, removals aside.
    #[schema(value_type = Option<UnsignedDecimal>)]
    median_locked_share: Option<Decimal>,
    /// From the pool's creation to the vesting's last release.
    #[schema(value_type = Option<SignedDecimal>)]
    median_vesting_seconds: Option<Decimal>,
}

impl From<MeteoraDammV2PoolBirthLocks> for PoolCreationsMeteoraDammV2Response {
    fn from(locks: MeteoraDammV2PoolBirthLocks) -> Self {
        let vesting = |lock: MeteoraDammV2BirthLock| VestingLockResponse {
            pools: lock.pools,
            median_locked_share: lock.median_locked_share,
            median_vesting_seconds: lock.median_vesting_seconds,
        };
        Self {
            locks: PoolBirthLocksResponse {
                none: NoLockResponse {
                    pools: locks.none.pools,
                },
                vesting: vesting(locks.vesting),
                permanent: PermanentLockResponse {
                    pools: locks.permanent.pools,
                    median_locked_share: locks.permanent.median_locked_share,
                },
                both: vesting(locks.both),
            },
        }
    }
}

/// The DAMM v2 block of a row whose protocol part is DAMM v2's.
pub(in crate::http::dto::response::pool_creations) fn meteora_damm_v2_of(
    part: Option<PoolCreationsPart>,
) -> Option<PoolCreationsMeteoraDammV2Response> {
    // ⚠️ An irrefutable pattern: another variant fails the build here instead of reading `null`.
    part.map(|PoolCreationsPart::MeteoraDammV2(locks)| locks.into())
}
