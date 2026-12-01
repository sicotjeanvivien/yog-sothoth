//! Request DTO for the lists of rotation runs, under a protocol and under a pool.

mod rotation_runs_params;
mod sort_param;

use yog_core::domain::{RotationRunCursor, RotationRunOrder, RotationRunScope, Window};

use crate::http::{cursor::decode_rotation_run_cursor, error::ApiError};

pub(crate) use rotation_runs_params::RotationRunsParams;

#[derive(Debug)]
pub(crate) struct ListRotationRunsRequest {
    pub(crate) window: Window,
    pub(crate) order: RotationRunOrder,
    pub(crate) cursor: Option<RotationRunCursor>,
    pub(crate) limit: i64,
}

impl ListRotationRunsRequest {
    pub(crate) fn parse(
        params: RotationRunsParams,
        scope: RotationRunScope,
    ) -> Result<Self, ApiError> {
        super::validate_limit(params.limit)?;
        let window = params.window.into();
        let order = params.sort.into();
        let cursor = params
            .cursor
            .as_deref()
            .map(|raw| {
                super::non_empty("cursor", raw)
                    .and_then(|raw| decode_rotation_run_cursor(raw, scope, window, order))
            })
            .transpose()?;
        // ⚠️ A key outside its own window is forged; the end is checked by the service.
        if let Some(c) = &cursor {
            let from = c.as_of - window.duration();
            if c.started_at < from || c.started_at >= c.as_of {
                return Err(ApiError::BadRequest(
                    "invalid cursor: its window is not one this list serves".to_string(),
                ));
            }
        }
        Ok(Self {
            window,
            order,
            cursor,
            limit: params.limit,
        })
    }
}
