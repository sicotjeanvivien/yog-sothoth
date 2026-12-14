use rust_decimal::Decimal;

/// The DAMM v2 pools born over a period or a bucket, by the locks their creation transaction
/// put on their starting liquidity. The four counts sum to the pools born.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeteoraDammV2PoolBirthLocks {
    pub none: MeteoraDammV2BirthLock,
    pub vesting: MeteoraDammV2BirthLock,
    pub permanent: MeteoraDammV2BirthLock,
    pub both: MeteoraDammV2BirthLock,
}

/// The pools born under one kind of lock. Each median is `None` without a pool that has it:
/// no lock has no share, a permanent lock no duration, a slot-counted vesting no instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeteoraDammV2BirthLock {
    pub pools: i64,
    pub median_locked_share: Option<Decimal>,
    pub median_vesting_seconds: Option<Decimal>,
}
