use crate::http::{
    AppState,
    dto::{
        PoolSwapBucketResponse, ProtocolSwapActivityBucketResponse, ProtocolSwapSeriesResponse,
        SwapSeriesResponse,
        request::{SeriesParams, parse_protocol},
    },
    error::ApiError,
};
use axum::{
    Json,
    extract::{Path, Query, State},
};

#[utoipa::path(
    get,
    path = "/api/swaps/series",
    params(SeriesParams),
    responses((
        status = 200,
        description = "Each protocol's swaps by `interval`, the window's own step by default: 5 minutes over `1h`, an hour over `24h`, 6 hours over `7d`, a day over `30d`.",
        body = ProtocolSwapSeriesResponse<ProtocolSwapActivityBucketResponse>
    ))
)]
pub(crate) async fn get_swaps_series(
    State(state): State<AppState>,
    Query(params): Query<SeriesParams>,
) -> Result<Json<ProtocolSwapSeriesResponse<ProtocolSwapActivityBucketResponse>>, ApiError> {
    list_series(&state, params, None).await
}

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/swaps/series",
    params(SeriesParams),
    responses((
        status = 200,
        description = "The protocol's swaps by `interval`, under the rules of `/api/swaps/series`.",
        body = ProtocolSwapSeriesResponse<ProtocolSwapActivityBucketResponse>
    ))
)]
pub(crate) async fn get_protocol_swaps_series(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<SeriesParams>,
) -> Result<Json<ProtocolSwapSeriesResponse<ProtocolSwapActivityBucketResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    list_series(&state, params, Some(protocol)).await
}

#[utoipa::path(
    get,
    path = "/api/pools/{pool}/swaps/series",
    params(SeriesParams),
    responses((
        status = 200,
        description = "The pool's swaps by `interval`, under the rules of `/api/swaps/series`.",
        body = SwapSeriesResponse<PoolSwapBucketResponse>
    ))
)]
pub(crate) async fn get_pool_swaps_series(
    State(state): State<AppState>,
    Path(pool): Path<String>,
    Query(params): Query<SeriesParams>,
) -> Result<Json<SwapSeriesResponse<PoolSwapBucketResponse>>, ApiError> {
    let (window, interval) = params.parse()?;
    let pool = super::super::known_pool(&state, &pool).await?;
    let measured = state
        .swap_activity_service
        .list_pool_swap_series(window, interval, pool.pool_address)
        .await?;
    Ok(Json(SwapSeriesResponse::new(window, interval, measured)))
}

async fn list_series(
    state: &AppState,
    params: SeriesParams,
    protocol: Option<yog_core::domain::Protocol>,
) -> Result<Json<ProtocolSwapSeriesResponse<ProtocolSwapActivityBucketResponse>>, ApiError> {
    let (window, interval) = params.parse()?;
    let measured = state
        .swap_activity_service
        .list_swap_series(window, interval, protocol)
        .await?;
    Ok(Json(ProtocolSwapSeriesResponse::new(
        window, interval, measured,
    )))
}
