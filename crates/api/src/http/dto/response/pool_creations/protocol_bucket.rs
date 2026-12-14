//! A bucket of `pool-creations/series`.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::{PoolCreations, ProtocolBucket};

use super::meteora_damm_v2_response::{PoolCreationsMeteoraDammV2Response, meteora_damm_v2_of};
use crate::http::dto::response::protocols::ProtocolResponse;
use crate::http::dto::schema::Count;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtocolPoolCreationsBucketResponse {
    protocol: ProtocolResponse,
    from: DateTime<Utc>,
    #[schema(value_type = Count)]
    pools: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    meteora_damm_v2: Option<PoolCreationsMeteoraDammV2Response>,
}

impl From<ProtocolBucket<PoolCreations>> for ProtocolPoolCreationsBucketResponse {
    fn from(b: ProtocolBucket<PoolCreations>) -> Self {
        Self {
            protocol: b.protocol.into(),
            from: b.from,
            pools: b.value.pools,
            meteora_damm_v2: meteora_damm_v2_of(b.value.protocol_part),
        }
    }
}

#[cfg(test)]
#[path = "tests/protocol_bucket_tests.rs"]
mod tests;
