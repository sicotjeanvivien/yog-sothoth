use axum::{
    Json,
    extract::{Path, Query, State},
};
use yog_core::domain::{Protocol, RotationRunScope};

use crate::http::{
    AppState,
    dto::{
        RotationRunResponse, WindowedPageResponse,
        request::{ListRotationRunsRequest, RotationRunsParams, parse_pool, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/rotation-runs",
    params(RotationRunsParams),
    responses((
        status = 200,
        description = "A page of the protocol's rotation runs started in the window, in the order \
                       asked, through the last tranche written; empty while not covered.",
        body = WindowedPageResponse<RotationRunResponse>
    ))
)]
pub(crate) async fn list_protocol_rotation_runs(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<RotationRunsParams>,
) -> Result<Json<WindowedPageResponse<RotationRunResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    list_runs(
        &state,
        params,
        RotationRunScope::Protocol(protocol),
        protocol,
    )
    .await
}

#[utoipa::path(
    get,
    path = "/api/pools/{pool}/rotation-runs",
    params(RotationRunsParams),
    responses((
        status = 200,
        description = "A page of the pool's rotation runs started in the window, in the order \
                       asked, through the last tranche written; empty while not covered.",
        body = WindowedPageResponse<RotationRunResponse>
    ))
)]
pub(crate) async fn list_pool_rotation_runs(
    State(state): State<AppState>,
    Path(pool): Path<String>,
    Query(params): Query<RotationRunsParams>,
) -> Result<Json<WindowedPageResponse<RotationRunResponse>>, ApiError> {
    let address = parse_pool(&pool)?;
    let scope = RotationRunScope::Pool(address);
    let request = ListRotationRunsRequest::parse(params, scope)?;
    let pool = super::super::known_pool(&state, &pool).await?;
    read_runs(&state, request, scope, pool.protocol).await
}

async fn list_runs(
    state: &AppState,
    params: RotationRunsParams,
    scope: RotationRunScope,
    protocol: Protocol,
) -> Result<Json<WindowedPageResponse<RotationRunResponse>>, ApiError> {
    let request = ListRotationRunsRequest::parse(params, scope)?;
    read_runs(state, request, scope, protocol).await
}

async fn read_runs(
    state: &AppState,
    request: ListRotationRunsRequest,
    scope: RotationRunScope,
    protocol: Protocol,
) -> Result<Json<WindowedPageResponse<RotationRunResponse>>, ApiError> {
    let measured = state
        .rotation_run_service
        .list_runs(
            request.window,
            scope,
            protocol,
            request.order,
            request.cursor,
            request.limit,
        )
        .await?;
    Ok(Json(WindowedPageResponse::new(request.window, measured)?))
}
