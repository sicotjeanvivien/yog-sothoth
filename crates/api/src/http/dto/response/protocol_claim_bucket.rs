use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{ClaimTotals, ProtocolBucket};

use super::protocol_claim_totals::ProtocolClaimTotalsResponse;

/// A bucket of the series; `owners` is distinct over the bucket.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtocolClaimBucketResponse {
    from: DateTime<Utc>,
    #[serde(flatten)]
    totals: ProtocolClaimTotalsResponse,
}

impl From<ProtocolBucket<ClaimTotals>> for ProtocolClaimBucketResponse {
    fn from(b: ProtocolBucket<ClaimTotals>) -> Self {
        Self {
            from: b.from,
            totals: ProtocolClaimTotalsResponse::new(b.protocol, b.value),
        }
    }
}

#[cfg(test)]
#[path = "tests/protocol_claim_bucket_tests.rs"]
mod tests;
