//! A protocol's or a pool's valued liquidity moves, and what they bring and take. Each USD sum
//! comes with its coverage, `movesValued` of `moves`.

mod flows;
mod item;
mod protocol_flows;
mod protocol_flows_bucket;

pub(crate) use item::LiquidityMoveResponse;
pub(crate) use protocol_flows::ProtocolLiquidityFlowsResponse;
pub(crate) use protocol_flows_bucket::ProtocolLiquidityFlowsBucketResponse;
