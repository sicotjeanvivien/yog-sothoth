/// What a locked reading did: one per hour, written apart from the hour's TVL, which it completes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockedReading {
    Written,
    /// The hour already had its locked reading: nothing written.
    AlreadyWritten,
    /// The hour has no TVL to complete: nothing written.
    WithoutTvl,
}
