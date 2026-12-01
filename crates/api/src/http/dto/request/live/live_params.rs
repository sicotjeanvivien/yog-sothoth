use serde::Deserialize;
use utoipa::IntoParams;

/// The query of a live connection.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
pub(crate) struct LiveParams {
    /// The collections to receive, comma-separated: `signals` and the on-chain event
    /// collections but `swaps` (`liquidity-changes`, `pool-creations`…).
    #[param(min_length = 1, example = "signals,liquidity-changes")]
    pub(super) topics: String,
}
