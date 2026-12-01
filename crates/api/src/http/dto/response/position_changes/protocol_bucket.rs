use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{PositionChangeCounts, ProtocolBucket};

use super::protocol_totals::ProtocolPositionChangeTotalsResponse;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtocolPositionChangeBucketResponse {
    from: DateTime<Utc>,
    #[serde(flatten)]
    counts: ProtocolPositionChangeTotalsResponse,
}

impl From<ProtocolBucket<PositionChangeCounts>> for ProtocolPositionChangeBucketResponse {
    fn from(b: ProtocolBucket<PositionChangeCounts>) -> Self {
        Self {
            from: b.from,
            counts: ProtocolPositionChangeTotalsResponse::new(b.protocol, b.value),
        }
    }
}

#[cfg(test)]
#[path = "tests/protocol_bucket_tests.rs"]
mod tests;
