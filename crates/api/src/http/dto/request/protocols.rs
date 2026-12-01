//! Request DTO for `GET /api/protocols`.

mod protocols_params;

use yog_core::domain::Protocol;

use crate::http::{cursor::decode_protocol_cursor, error::ApiError};
pub(crate) use protocols_params::ProtocolsParams;

#[derive(Debug)]
pub(crate) struct ListProtocolsRequest {
    /// The last protocol of the page before.
    pub(crate) after: Option<Protocol>,
    pub(crate) limit: i64,
}

impl ListProtocolsRequest {
    pub(crate) fn parse(params: ProtocolsParams) -> Result<Self, ApiError> {
        super::validate_limit(params.limit)?;
        let after = params
            .cursor
            .as_deref()
            .map(|raw| super::non_empty("cursor", raw).and_then(decode_protocol_cursor))
            .transpose()?;
        Ok(Self {
            after,
            limit: params.limit,
        })
    }
}
