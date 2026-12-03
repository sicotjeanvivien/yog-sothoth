use axum::Json;
use solana_pubkey::Pubkey;
use yog_core::domain::ClaimKind;

use crate::application::Measured;
use crate::http::{
    AppState,
    dto::{
        ProtocolClaimBucketResponse, ProtocolClaimTotalsResponse, SeriesResponse, WindowedResponse,
        request::{MeasureWindowParams, SeriesParams, parse_pool, parse_protocol},
    },
    error::ApiError,
};

pub(super) mod announcements;
pub(super) mod auth;
pub(super) mod health;
pub(super) mod ingestion;
pub(super) mod liquidity_changes;
pub(super) mod liquidity_moves;
pub(super) mod liquidity_turnover;
pub(super) mod live;
pub(super) mod network;
pub(super) mod pool_changes;
pub(super) mod pool_creations;
pub(super) mod pool_discoveries;
pub(super) mod pools;
pub(super) mod position_changes;
pub(super) mod position_fee_claims;
pub(super) mod position_first_deposits;
pub(super) mod protocol_fee_claims;
pub(super) mod protocols;
pub(super) mod reward_changes;
pub(super) mod reward_claims;
pub(super) mod rotation_runs;
pub(super) mod signals;
pub(super) mod swaps;
pub(super) mod tokens;
pub(super) mod tvl;
pub(super) mod vesting_unlocks;
pub(super) mod windows;

/// The token of the path, or a 404 when the catalog has not fetched its metadata.
async fn known_token(state: &AppState, mint: Pubkey) -> Result<(), ApiError> {
    state
        .token_service
        .find_metadata(&mint)
        .await?
        .map(|_| ())
        .ok_or_else(|| ApiError::NotFound(format!("token not found: {mint}")))
}

/// The pool of the path, or a 404 when the catalog does not know it.
async fn known_pool(state: &AppState, raw: &str) -> Result<yog_core::domain::Pool, ApiError> {
    let address: Pubkey = parse_pool(raw)?;
    state
        .pool_service
        .find_pool(address)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("pool not found: {address}")))
}

/// The claims of positions' fees and rewards, valued by yog-analytic. Their coverage starts at the
/// first tranche their writer valued.
async fn get_claim_totals(
    state: &AppState,
    protocol: &str,
    params: MeasureWindowParams,
    kind: ClaimKind,
) -> Result<Json<WindowedResponse<ProtocolClaimTotalsResponse>>, ApiError> {
    let protocol = parse_protocol(protocol)?;
    let window = params.window.into();
    let measured = state
        .claim_totals_service
        .get_claim_totals(kind, window, protocol)
        .await?;
    let measured = Measured {
        period: measured.period,
        items: measured
            .items
            .into_iter()
            .map(|totals| ProtocolClaimTotalsResponse::new(protocol, totals))
            .collect::<Vec<_>>(),
    };
    Ok(Json(WindowedResponse::new(window, measured)))
}

async fn list_claim_series(
    state: &AppState,
    protocol: &str,
    params: SeriesParams,
    kind: ClaimKind,
) -> Result<Json<SeriesResponse<ProtocolClaimBucketResponse>>, ApiError> {
    let protocol = parse_protocol(protocol)?;
    let (window, interval) = params.parse()?;
    let measured = state
        .claim_totals_service
        .list_claim_series(kind, window, interval, protocol)
        .await?;
    Ok(Json(SeriesResponse::new(window, interval, measured)))
}
