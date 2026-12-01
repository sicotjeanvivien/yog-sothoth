use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::SwapBucket;

use super::activity::SwapActivityResponse;

/// Every protocol's swaps over one bucket.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct SwapBucketTotalResponse {
    from: DateTime<Utc>,
    #[serde(flatten)]
    activity: SwapActivityResponse,
}

impl From<SwapBucket> for SwapBucketTotalResponse {
    fn from(bucket: SwapBucket) -> Self {
        Self {
            from: bucket.from,
            activity: bucket.activity.into(),
        }
    }
}
