//! Request DTO for the on-chain event collections, at the root, under a protocol and under a
//! pool.

mod events_params;
mod events_window;

use chrono::{TimeDelta, Utc};
use yog_core::domain::{EventCursor, EventScope, Window};

use crate::http::{
    cursor::{EventCollection, decode_event_cursor},
    error::ApiError,
};

pub(crate) use events_params::EventsParams;
pub(super) use events_window::EventsWindow;

/// How long past its widest window a cursor's start stays accepted, for pages read slowly.
const CURSOR_WINDOW_MARGIN: TimeDelta = TimeDelta::hours(1);

#[derive(Debug)]
pub(crate) struct ListEventsRequest {
    pub(crate) scope: EventScope,
    pub(crate) window: Window,
    pub(crate) cursor: Option<EventCursor>,
    pub(crate) limit: i64,
}

impl ListEventsRequest {
    pub(crate) fn parse<W: EventsWindow>(
        params: EventsParams<W>,
        collection: EventCollection,
        scope: EventScope,
    ) -> Result<Self, ApiError> {
        super::validate_limit(params.limit)?;
        let window: Window = params.window.into();
        let cursor = params
            .cursor
            .as_deref()
            .map(|raw| {
                super::non_empty("cursor", raw)
                    .and_then(|raw| decode_event_cursor(raw, collection, scope))
            })
            .transpose()?;
        // ⚠️ The cursor's start is the client's to send: unchecked, a forged one reads past the
        // widest window the list serves.
        if let Some(c) = &cursor
            && (c.at < c.from || c.from < Utc::now() - W::LONGEST.duration() - CURSOR_WINDOW_MARGIN)
        {
            return Err(ApiError::BadRequest(
                "invalid cursor: its window is not one this list serves".to_string(),
            ));
        }
        Ok(Self {
            scope,
            window,
            cursor,
            limit: params.limit,
        })
    }
}

#[cfg(test)]
#[path = "tests/list_events_tests.rs"]
mod tests;
