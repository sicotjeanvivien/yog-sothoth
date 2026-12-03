//! The resource `position-first-deposits`: the first deposit of each position opened in a pool that
//! already existed, by protocol over a window or a bucket.

mod protocol_bucket;
mod protocol_totals;

pub(crate) use protocol_bucket::ProtocolPositionFirstDepositsBucketResponse;
pub(crate) use protocol_totals::ProtocolPositionFirstDepositsResponse;
