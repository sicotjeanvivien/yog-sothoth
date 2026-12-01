use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "change", rename_all = "snake_case")]
pub(super) enum MeteoraDammV2BpsChangeResponse {
    Unchanged,
    Set { value: u16 },
}
