use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;

use crate::application::PreviousVolume;
use crate::http::dto::schema::UnsignedDecimal;

/// The window before this one: whether the facts cover it whole, and the volume over it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PreviousVolumeResponse {
    covered: bool,
    #[schema(value_type = Option<UnsignedDecimal>)]
    volume_usd: Option<Decimal>,
}

impl From<PreviousVolume> for PreviousVolumeResponse {
    fn from(previous: PreviousVolume) -> Self {
        Self {
            covered: previous.covered,
            volume_usd: previous.volume_usd,
        }
    }
}
