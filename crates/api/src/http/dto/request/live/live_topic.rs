/// A collection the live stream carries: its name on the wire is its topic and its event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum LiveTopic {
    Signals,
    LiquidityChanges,
    PoolCreations,
    PositionChanges,
    PositionFeeClaims,
    ProtocolFeeClaims,
    RewardClaims,
    RewardChanges,
    PoolChanges,
}

impl LiveTopic {
    /// ⚠️ `swaps` is not one of them: dozens a second would drown both the page and the API.
    pub(super) const SERVED: [Self; 9] = [
        Self::Signals,
        Self::LiquidityChanges,
        Self::PoolCreations,
        Self::PositionChanges,
        Self::PositionFeeClaims,
        Self::ProtocolFeeClaims,
        Self::RewardClaims,
        Self::RewardChanges,
        Self::PoolChanges,
    ];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Signals => "signals",
            Self::LiquidityChanges => "liquidity-changes",
            Self::PoolCreations => "pool-creations",
            Self::PositionChanges => "position-changes",
            Self::PositionFeeClaims => "position-fee-claims",
            Self::ProtocolFeeClaims => "protocol-fee-claims",
            Self::RewardClaims => "reward-claims",
            Self::RewardChanges => "reward-changes",
            Self::PoolChanges => "pool-changes",
        }
    }
}
