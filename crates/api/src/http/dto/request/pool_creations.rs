//! Request DTO for the ranking of a protocol's creators of pools.

mod creator_births_params;

use yog_core::domain::{CreatorBirthsCursor, Protocol, Window};

use crate::http::{cursor::decode_creator_births_cursor, error::ApiError};

pub(crate) use creator_births_params::CreatorBirthsParams;

#[derive(Debug)]
pub(crate) struct ListCreatorBirthsRequest {
    pub(crate) window: Window,
    pub(crate) cursor: Option<CreatorBirthsCursor>,
    pub(crate) limit: i64,
}

impl ListCreatorBirthsRequest {
    pub(crate) fn parse(params: CreatorBirthsParams, protocol: Protocol) -> Result<Self, ApiError> {
        // ⚠️ Only DAMM v2's births are written: another protocol would read as no creator at all.
        if protocol != Protocol::MeteoraDammV2 {
            return Err(ApiError::BadRequest(
                "`by-creator` is measured for meteora_damm_v2 only".to_owned(),
            ));
        }
        super::validate_limit(params.limit)?;
        let window = params.window.into();
        let cursor = params
            .cursor
            .as_deref()
            .map(|raw| {
                super::non_empty("cursor", raw)
                    .and_then(|raw| decode_creator_births_cursor(raw, protocol, window))
            })
            .transpose()?;
        Ok(Self {
            window,
            cursor,
            limit: params.limit,
        })
    }
}
