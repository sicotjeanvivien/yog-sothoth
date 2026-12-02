use crate::http::{
    AppState,
    dto::{
        PoolSwapActivityResponse, ProtocolSwapActivityResponse, ProtocolSwapTotalsResponse,
        SwapTotalsResponse,
        request::{MeasureActivityParams, MeasureWindowParams, parse_protocol},
    },
    error::ApiError,
};
use axum::{
    Json,
    extract::{Path, Query, State},
};

#[utoipa::path(
    get,
    path = "/api/swaps/totals",
    params(MeasureActivityParams),
    responses((
        status = 200,
        description = "Each protocol's swaps over the window.",
        body = ProtocolSwapTotalsResponse<ProtocolSwapActivityResponse>
    ))
)]
pub(crate) async fn get_swap_totals(
    State(state): State<AppState>,
    Query(params): Query<MeasureActivityParams>,
) -> Result<Json<ProtocolSwapTotalsResponse<ProtocolSwapActivityResponse>>, ApiError> {
    get_totals(&state, params, None).await
}

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/swaps/totals",
    params(MeasureActivityParams),
    responses((
        status = 200,
        description = "The protocol's swaps over the window.",
        body = ProtocolSwapTotalsResponse<ProtocolSwapActivityResponse>
    ))
)]
pub(crate) async fn get_protocol_swap_totals(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<MeasureActivityParams>,
) -> Result<Json<ProtocolSwapTotalsResponse<ProtocolSwapActivityResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    get_totals(&state, params, Some(protocol)).await
}

#[utoipa::path(
    get,
    path = "/api/pools/{pool}/swaps/totals",
    params(MeasureWindowParams),
    responses((
        status = 200,
        description = "The pool's swaps over the window, 0 when it did not swap; no row before it was first seen.",
        body = SwapTotalsResponse<PoolSwapActivityResponse>
    ))
)]
pub(crate) async fn get_pool_swap_totals(
    State(state): State<AppState>,
    Path(pool): Path<String>,
    Query(params): Query<MeasureWindowParams>,
) -> Result<Json<SwapTotalsResponse<PoolSwapActivityResponse>>, ApiError> {
    let pool = super::super::known_pool(&state, &pool).await?;
    let window = params.window.into();
    let measured = state
        .swap_activity_service
        .get_pool_swap_totals(window, pool.pool_address)
        .await?;
    Ok(Json(SwapTotalsResponse::new(window, None, measured)))
}

async fn get_totals(
    state: &AppState,
    params: MeasureActivityParams,
    protocol: Option<yog_core::domain::Protocol>,
) -> Result<Json<ProtocolSwapTotalsResponse<ProtocolSwapActivityResponse>>, ApiError> {
    let window = params.window.into();
    let offset = params.offset.map(Into::into);
    let totals = state
        .swap_activity_service
        .get_swap_totals(window, offset, protocol)
        .await?;
    Ok(Json(ProtocolSwapTotalsResponse::new(
        window, offset, totals,
    )))
}
