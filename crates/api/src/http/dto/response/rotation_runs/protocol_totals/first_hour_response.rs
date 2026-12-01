use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::RunsFirstHour;

use crate::http::dto::schema::{Count, UnsignedDecimal};

/// The runs whose first hour ended before the window did, their volume, and its part in it.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct RotationRunsFirstHourResponse {
    #[schema(value_type = Count)]
    runs: i64,
    #[schema(value_type = UnsignedDecimal)]
    volume_usd: Decimal,
    #[schema(value_type = UnsignedDecimal)]
    in_first_hour_usd: Decimal,
}

impl From<RunsFirstHour> for RotationRunsFirstHourResponse {
    fn from(first_hour: RunsFirstHour) -> Self {
        Self {
            runs: first_hour.runs,
            volume_usd: first_hour.volume_usd,
            in_first_hour_usd: first_hour.in_first_hour_usd,
        }
    }
}
