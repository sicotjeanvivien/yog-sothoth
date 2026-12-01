use std::collections::BTreeMap;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};

#[cfg(test)]
use super::decode_b64_json;
#[cfg(test)]
use crate::http::error::ApiError;

/// Where a live connection stands: the id of the last item delivered, per source — a table, or
/// `signals`. The `id` of each message; the client reads nothing in it, so what it holds may change.
/// ⚠️ One position per source: an id is unique in its table only, and says nothing of the others.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct LiveCursor(BTreeMap<String, i64>);

impl LiveCursor {
    pub(crate) fn record(&mut self, source: &str, id: i64) {
        self.0.insert(source.to_string(), id);
    }

    pub(crate) fn encode(&self) -> Result<String, serde_json::Error> {
        serde_json::to_vec(self).map(|json| URL_SAFE_NO_PAD.encode(json))
    }

    #[cfg(test)]
    pub(crate) fn decode(raw: &str) -> Result<Self, ApiError> {
        decode_b64_json(raw)
    }

    #[cfg(test)]
    pub(crate) fn position(&self, source: &str) -> Option<i64> {
        self.0.get(source).copied()
    }
}
