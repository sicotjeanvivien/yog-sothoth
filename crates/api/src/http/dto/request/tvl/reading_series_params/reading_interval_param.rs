use serde::Deserialize;
use utoipa::ToSchema;

use crate::application::SeriesInterval;

/// The step of a series of readings: one per hour measured.
#[derive(Debug, Deserialize, Clone, Copy, ToSchema)]
pub(crate) enum ReadingIntervalParam {
    #[serde(rename = "1h")]
    Hour,
}

impl From<ReadingIntervalParam> for SeriesInterval {
    fn from(value: ReadingIntervalParam) -> Self {
        match value {
            ReadingIntervalParam::Hour => SeriesInterval::Hour,
        }
    }
}
