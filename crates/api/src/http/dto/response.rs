mod announcements;
mod auth;
mod coverage_unit;
mod health;
mod ingestion;
mod interval;
mod liquidity_changes;
mod liquidity_moves;
mod liquidity_turnover;
mod network;
mod page;
mod pool_changes;
mod pool_creations;
mod pool_discoveries;
mod pools;
mod position_changes;
mod position_fee_claims;
mod position_first_deposits;
mod protocols;
// Visible: target of a doc link (http/error.rs).
pub(crate) mod problem;
mod protocol_claim_bucket;
mod protocol_claim_totals;
mod protocol_fee_claims;
mod reading;
mod reward_changes;
mod reward_claims;
mod rotation_runs;
mod series;
mod signals;
mod swaps;
mod tokens;
mod tranche_window;
mod tvl;
mod vesting_unlocks;
mod windowed;
mod windowed_page;
mod windows;

pub(crate) use announcements::AnnouncementEntryResponse;
pub(crate) use auth::TicketResponse;
pub(crate) use health::{
    ReadinessChecksReportResponse, ReadinessComponentStatusResponse, ReadinessResponse,
    ReadinessStatusResponse,
};
pub(crate) use ingestion::IngestionResponse;
pub(crate) use liquidity_changes::LiquidityChangeEventResponse;
pub(crate) use liquidity_moves::{
    LiquidityMoveResponse, ProtocolLiquidityFlowsBucketResponse, ProtocolLiquidityFlowsResponse,
};
pub(crate) use liquidity_turnover::LiquidityTurnoverTotalsResponse;
pub(crate) use network::NetworkResponse;
pub(crate) use page::PageResponse;
pub(crate) use pool_changes::PoolChangeEventResponse;
pub(crate) use pool_creations::{
    CreatorBirthsResponse, PoolCreationEventResponse, PoolCreationTotalsResponse,
    ProtocolPoolCreationsBucketResponse, ProtocolPoolCreationsResponse,
};
pub(crate) use pool_discoveries::ProtocolDiscoveredTvlResponse;
pub(crate) use pools::{PoolDetailResponse, PoolResponse};
pub(crate) use position_changes::{
    PositionChangeEventResponse, ProtocolPositionChangeBucketResponse,
    ProtocolPositionChangeTotalsResponse,
};
pub(crate) use position_fee_claims::PositionFeeClaimEventResponse;
pub(crate) use position_first_deposits::{
    ProtocolPositionFirstDepositsBucketResponse, ProtocolPositionFirstDepositsResponse,
};
pub(crate) use problem::{PROBLEM_CONTENT_TYPE, ProblemDetailsResponse};
pub(crate) use protocol_claim_bucket::ProtocolClaimBucketResponse;
pub(crate) use protocol_claim_totals::ProtocolClaimTotalsResponse;
pub(crate) use protocol_fee_claims::ProtocolFeeClaimEventResponse;
pub(crate) use protocols::{ProtocolCatalogPageResponse, ProtocolCatalogResponse};
pub(crate) use reading::ReadingResponse;
pub(crate) use reward_changes::RewardChangeEventResponse;
pub(crate) use reward_claims::RewardClaimEventResponse;
pub(crate) use rotation_runs::{
    ProtocolRotationRunBucketResponse, ProtocolRotationRunTotalsResponse, RotationRunResponse,
    RunSplitSeriesResponse,
};
pub(crate) use series::SeriesResponse;
pub(crate) use signals::SignalResponse;
pub(crate) use swaps::{
    PoolSwapActivityResponse, PoolSwapBucketResponse, ProtocolSwapActivityBucketResponse,
    ProtocolSwapActivityResponse, ProtocolSwapSeriesResponse, ProtocolSwapTotalsResponse,
    SwapEventResponse, SwapSeriesResponse, SwapTotalsResponse, TokenActivityPageResponse,
};
pub(crate) use tokens::{TokenPriceResponse, TokenResponse};
pub(crate) use tranche_window::TrancheWindowedResponse;
pub(crate) use tvl::{
    ProtocolTvlChangeResponse, ProtocolTvlResponse, TokenTvlPageResponse, TvlTotalsResponse,
};
pub(crate) use vesting_unlocks::VestingUnlockPageResponse;
pub(crate) use windowed::WindowedResponse;
pub(crate) use windowed_page::WindowedPageResponse;
pub(crate) use windows::WindowsResponse;

#[cfg(test)]
#[path = "response/tests/protocols_combined_tests.rs"]
mod protocols_combined_tests;
