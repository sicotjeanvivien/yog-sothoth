use serde::Serialize;
use utoipa::ToSchema;

use crate::http::dto::schema::U128String;

#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "change", rename_all = "snake_case")]
pub(super) enum MeteoraDammV2NumeratorChangeResponse {
    Unchanged,
    Set {
        #[schema(value_type = U128String)]
        value: String,
    },
}
