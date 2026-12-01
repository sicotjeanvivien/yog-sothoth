use serde::Serialize;
use utoipa::ToSchema;

/// The lock a move's transaction puts on a position.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum LiquidityMoveLockResponse {
    None,
    Vesting,
    Permanent,
}
