use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{PositionFirstDeposits, ProtocolBucket};

use super::protocol_totals::ProtocolPositionFirstDepositsResponse;

/// A bucket of the series; its median is the bucket's own.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtocolPositionFirstDepositsBucketResponse {
    from: DateTime<Utc>,
    #[serde(flatten)]
    totals: ProtocolPositionFirstDepositsResponse,
}

impl From<ProtocolBucket<PositionFirstDeposits>> for ProtocolPositionFirstDepositsBucketResponse {
    fn from(b: ProtocolBucket<PositionFirstDeposits>) -> Self {
        Self {
            from: b.from,
            totals: ProtocolPositionFirstDepositsResponse::new(b.protocol, b.value),
        }
    }
}

#[cfg(test)]
#[path = "tests/protocol_bucket_tests.rs"]
mod tests;
