//! A row of `pool-creations/totals`: the pools a protocol created over the window.

use serde::Serialize;
use utoipa::ToSchema;
use yog_core::domain::ProtocolPoolCreations;

use super::meteora_damm_v2_response::{PoolCreationsMeteoraDammV2Response, meteora_damm_v2_of};
use crate::http::dto::response::protocols::ProtocolResponse;
use crate::http::dto::schema::Count;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProtocolPoolCreationsResponse {
    protocol: ProtocolResponse,
    #[schema(value_type = Count)]
    pools: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    meteora_damm_v2: Option<PoolCreationsMeteoraDammV2Response>,
}

impl From<ProtocolPoolCreations> for ProtocolPoolCreationsResponse {
    fn from(c: ProtocolPoolCreations) -> Self {
        Self {
            protocol: c.protocol.into(),
            pools: c.pools,
            meteora_damm_v2: meteora_damm_v2_of(c.protocol_part),
        }
    }
}
