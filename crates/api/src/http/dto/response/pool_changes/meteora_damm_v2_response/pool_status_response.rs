use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::MeteoraDammV2SetPoolStatusEvent;

/// The pool's status set, the raw byte as the program wrote it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::http::dto::response::pool_changes) struct MeteoraDammV2PoolStatusResponse {
    status: u8,
}

impl From<MeteoraDammV2SetPoolStatusEvent> for MeteoraDammV2PoolStatusResponse {
    fn from(e: MeteoraDammV2SetPoolStatusEvent) -> Self {
        Self { status: e.status }
    }
}
