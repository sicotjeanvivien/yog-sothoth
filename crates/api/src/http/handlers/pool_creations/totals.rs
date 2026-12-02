use axum::{
    Json,
    extract::{Path, Query, State},
};
use yog_core::domain::Protocol;

use crate::http::{
    AppState,
    dto::{
        PoolCreationTotalsResponse, ProtocolPoolCreationsResponse,
        request::{MeasureWindowParams, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/pool-creations/totals",
    params(MeasureWindowParams),
    responses((
        status = 200,
        description = "Each protocol's pools created over the window.",
        body = PoolCreationTotalsResponse<ProtocolPoolCreationsResponse>
    ))
)]
pub(crate) async fn get_pool_creation_totals(
    State(state): State<AppState>,
    Query(params): Query<MeasureWindowParams>,
) -> Result<Json<PoolCreationTotalsResponse<ProtocolPoolCreationsResponse>>, ApiError> {
    get_totals(&state, params, None).await
}

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/pool-creations/totals",
    params(MeasureWindowParams),
    responses((
        status = 200,
        description = "The protocol's pools created over the window.",
        body = PoolCreationTotalsResponse<ProtocolPoolCreationsResponse>
    ))
)]
pub(crate) async fn get_protocol_pool_creation_totals(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<MeasureWindowParams>,
) -> Result<Json<PoolCreationTotalsResponse<ProtocolPoolCreationsResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    get_totals(&state, params, Some(protocol)).await
}

async fn get_totals(
    state: &AppState,
    params: MeasureWindowParams,
    protocol: Option<Protocol>,
) -> Result<Json<PoolCreationTotalsResponse<ProtocolPoolCreationsResponse>>, ApiError> {
    let window = params.window.into();
    let measured = state
        .pool_creations_service
        .get_pool_creation_totals(window, protocol)
        .await?;
    Ok(Json(PoolCreationTotalsResponse::new(window, measured)))
}
