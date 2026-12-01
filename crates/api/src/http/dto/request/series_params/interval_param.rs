use serde::Deserialize;
use utoipa::ToSchema;

use crate::application::SeriesInterval;

/// The step of a series.
#[derive(Debug, Deserialize, Clone, Copy, ToSchema)]
pub(super) enum IntervalParam {
    #[serde(rename = "5m")]
    FiveMinutes,
    #[serde(rename = "1h")]
    Hour,
    #[serde(rename = "6h")]
    SixHours,
    #[serde(rename = "1d")]
    Day,
}

impl From<IntervalParam> for SeriesInterval {
    fn from(value: IntervalParam) -> Self {
        match value {
            IntervalParam::FiveMinutes => SeriesInterval::FiveMinutes,
            IntervalParam::Hour => SeriesInterval::Hour,
            IntervalParam::SixHours => SeriesInterval::SixHours,
            IntervalParam::Day => SeriesInterval::Day,
        }
    }
}
