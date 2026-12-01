use serde::Serialize;
use utoipa::ToSchema;

use crate::application::SeriesInterval;

/// The step of a series.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub(in crate::http::dto::response) enum IntervalResponse {
    #[serde(rename = "5m")]
    FiveMinutes,
    #[serde(rename = "1h")]
    Hour,
    #[serde(rename = "6h")]
    SixHours,
    #[serde(rename = "1d")]
    Day,
}

impl From<SeriesInterval> for IntervalResponse {
    fn from(interval: SeriesInterval) -> Self {
        match interval {
            SeriesInterval::FiveMinutes => Self::FiveMinutes,
            SeriesInterval::Hour => Self::Hour,
            SeriesInterval::SixHours => Self::SixHours,
            SeriesInterval::Day => Self::Day,
        }
    }
}
