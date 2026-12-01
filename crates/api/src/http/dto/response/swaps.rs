//! The resource `swaps`: a swap of the on-chain lists, the swaps of a scope over a period or a
//! bucket, and the swaps by token.

mod activity;
mod by_token;
mod by_token_page;
mod event;
mod pool_activity;
mod pool_bucket;
mod protocol_activity;
mod protocol_activity_bucket;

pub(in crate::http::dto::response) use activity::SwapActivityResponse;
pub(crate) use by_token_page::TokenActivityPageResponse;
pub(crate) use event::SwapEventResponse;
pub(crate) use pool_activity::PoolSwapActivityResponse;
pub(crate) use pool_bucket::PoolSwapBucketResponse;
pub(crate) use protocol_activity::ProtocolSwapActivityResponse;
pub(crate) use protocol_activity_bucket::ProtocolSwapActivityBucketResponse;
