use crate::domain::MeteoraDammV2PoolBirthLocks;

/// The part of a pool-creations row only one protocol has, the variant naming that protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolCreationsPart {
    MeteoraDammV2(MeteoraDammV2PoolBirthLocks),
}
