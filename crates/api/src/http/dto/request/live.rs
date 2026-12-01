//! Request DTO for `/api/live` and `/api/live/<entities>/{id}`: the topics of one connection.

mod live_params;
mod live_topic;

use yog_core::domain::Protocol;

use crate::http::error::ApiError;

pub(crate) use live_params::LiveParams;
pub(crate) use live_topic::LiveTopic;

/// One connection's topics, each once, and the entity it is restricted to.
#[derive(Debug)]
pub(crate) struct LiveRequest {
    pub(crate) topics: Vec<LiveTopic>,
    pub(crate) protocol: Option<Protocol>,
}

impl LiveRequest {
    /// ⚠️ A topic the stream does not serve is a 400, never ignored: the connection would open
    /// and stay silent, which a client cannot tell from a quiet feed.
    pub(crate) fn parse(params: LiveParams, protocol: Option<Protocol>) -> Result<Self, ApiError> {
        let raw = super::non_empty("topics", &params.topics)?;
        let mut topics = Vec::new();
        for name in raw.split(',') {
            let topic = LiveTopic::SERVED
                .into_iter()
                .find(|topic| topic.name() == name)
                .ok_or_else(|| ApiError::BadRequest(not_served(name)))?;
            if topics.contains(&topic) {
                return Err(ApiError::BadRequest(format!(
                    "`topics` names `{name}` twice"
                )));
            }
            topics.push(topic);
        }
        Ok(Self { topics, protocol })
    }
}

fn not_served(name: &str) -> String {
    let served: Vec<&str> = LiveTopic::SERVED.iter().map(|t| t.name()).collect();
    format!(
        "`topics`: `{name}` is not streamed; served: {}",
        served.join(", ")
    )
}
