use axum::{
    Json,
    extract::{Path, Query, State},
};
use yog_core::domain::Protocol;

use crate::http::{
    AppState,
    dto::{
        ProtocolPoolCreationsBucketResponse, SeriesResponse,
        request::{SeriesParams, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/pool-creations/series",
    params(SeriesParams),
    responses((
        status = 200,
        description = "Each protocol's pools created by `interval`, under the rules of `/api/swaps/series`.",
        body = SeriesResponse<ProtocolPoolCreationsBucketResponse>
    ))
)]
pub(crate) async fn get_pool_creations_series(
    State(state): State<AppState>,
    Query(params): Query<SeriesParams>,
) -> Result<Json<SeriesResponse<ProtocolPoolCreationsBucketResponse>>, ApiError> {
    list_series(&state, params, None).await
}

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/pool-creations/series",
    params(SeriesParams),
    responses((
        status = 200,
        description = "The protocol's pools created by `interval`, under the rules of `/api/swaps/series`.",
        body = SeriesResponse<ProtocolPoolCreationsBucketResponse>
    ))
)]
pub(crate) async fn get_protocol_pool_creations_series(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<SeriesParams>,
) -> Result<Json<SeriesResponse<ProtocolPoolCreationsBucketResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    list_series(&state, params, Some(protocol)).await
}

async fn list_series(
    state: &AppState,
    params: SeriesParams,
    protocol: Option<Protocol>,
) -> Result<Json<SeriesResponse<ProtocolPoolCreationsBucketResponse>>, ApiError> {
    let (window, interval) = params.parse()?;
    let measured = state
        .pool_creations_service
        .list_pool_creation_series(window, interval, protocol)
        .await?;
    Ok(Json(SeriesResponse::new(window, interval, measured)))
}
