use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum LiquidityMoveKindResponse {
    Create,
    Add,
    Remove,
}
