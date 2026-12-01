mod announcement;
mod coverage_unit;
mod ingestion;
mod interval;
mod liquidity_changes;
mod liquidity_move;
mod liquidity_turnover;
mod network;
mod page;
mod pool;
mod pool_changes;
mod pool_creations;
mod pool_detail;
mod position_changes;
mod position_fee_claims;
// Visible: target of a doc link (http/error.rs).
pub(crate) mod problem;
mod protocol;
mod protocol_catalog;
mod protocol_claim_bucket;
mod protocol_claim_totals;
mod protocol_discovered_tvl;
mod protocol_fee_claims;
mod protocol_liquidity_flows;
mod protocol_liquidity_flows_bucket;
mod readiness;
mod reading;
mod reward_changes;
mod reward_claims;
mod rotation_runs;
mod series;
mod signal;
mod swaps;
mod ticket;
mod token;
mod tranche_window;
mod tvl;
mod vesting_unlock;
mod windowed;
mod windowed_page;
mod windows;

pub(crate) use announcement::AnnouncementEntryResponse;
pub(crate) use ingestion::IngestionResponse;
pub(crate) use liquidity_changes::LiquidityChangeEventResponse;
pub(crate) use liquidity_move::LiquidityMoveResponse;
pub(crate) use liquidity_turnover::LiquidityTurnoverTotalsResponse;
pub(crate) use network::NetworkResponse;
pub(crate) use page::PageResponse;
pub(crate) use pool::PoolResponse;
pub(crate) use pool_changes::PoolChangeEventResponse;
pub(crate) use pool_creations::{
    PoolCreationEventResponse, PoolCreationTotalsResponse, ProtocolPoolCreationsBucketResponse,
    ProtocolPoolCreationsResponse,
};
pub(crate) use pool_detail::PoolDetailResponse;
pub(crate) use position_changes::{
    PositionChangeEventResponse, ProtocolPositionChangeBucketResponse,
    ProtocolPositionChangeTotalsResponse,
};
pub(crate) use position_fee_claims::PositionFeeClaimEventResponse;
pub(crate) use problem::{PROBLEM_CONTENT_TYPE, ProblemDetailsResponse};
pub(crate) use protocol_catalog::{ProtocolCatalogPageResponse, ProtocolCatalogResponse};
pub(crate) use protocol_claim_bucket::ProtocolClaimBucketResponse;
pub(crate) use protocol_claim_totals::ProtocolClaimTotalsResponse;
pub(crate) use protocol_discovered_tvl::ProtocolDiscoveredTvlResponse;
pub(crate) use protocol_fee_claims::ProtocolFeeClaimEventResponse;
pub(crate) use protocol_liquidity_flows::ProtocolLiquidityFlowsResponse;
pub(crate) use protocol_liquidity_flows_bucket::ProtocolLiquidityFlowsBucketResponse;
pub(crate) use readiness::{
    ChecksReportResponse, ComponentStatusResponse, ReadinessResponse, ReadinessStatusResponse,
};
pub(crate) use reading::ReadingResponse;
pub(crate) use reward_changes::RewardChangeEventResponse;
pub(crate) use reward_claims::RewardClaimEventResponse;
pub(crate) use rotation_runs::{
    ProtocolRotationRunBucketResponse, ProtocolRotationRunTotalsResponse, RotationRunResponse,
    RunSplitSeriesResponse,
};
pub(crate) use series::SeriesResponse;
pub(crate) use signal::SignalResponse;
pub(crate) use swaps::{
    PoolSwapActivityResponse, PoolSwapBucketResponse, ProtocolSwapActivityBucketResponse,
    ProtocolSwapActivityResponse, ProtocolSwapSeriesResponse, ProtocolSwapTotalsResponse,
    SwapEventResponse, SwapSeriesResponse, SwapTotalsResponse, TokenActivityPageResponse,
};
pub(crate) use ticket::TicketResponse;
pub(crate) use token::{TokenPriceResponse, TokenResponse};
pub(crate) use tranche_window::TrancheWindowedResponse;
pub(crate) use tvl::{
    ProtocolTvlChangeResponse, ProtocolTvlResponse, TokenTvlPageResponse, TvlTotalsResponse,
};
pub(crate) use vesting_unlock::VestingUnlockPageResponse;
pub(crate) use windowed::WindowedResponse;
pub(crate) use windowed_page::WindowedPageResponse;
pub(crate) use windows::WindowsResponse;

#[cfg(test)]
#[path = "response/tests/protocols_combined_tests.rs"]
mod protocols_combined_tests;
