use axum::{
    Json,
    extract::{Path, Query, State},
};

use yog_core::domain::{LiquidityMoveScope, Protocol};

use crate::http::{
    AppState,
    dto::{
        LiquidityMoveResponse, WindowedPageResponse,
        request::{LiquidityMovesParams, ListLiquidityMovesRequest, parse_pool, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/liquidity-moves",
    params(LiquidityMovesParams),
    responses((
        status = 200,
        description = "A page of the protocol's valued liquidity moves, in the order asked; \
                       empty while its liquidity does not cover the window whole.",
        body = WindowedPageResponse<LiquidityMoveResponse>
    ))
)]
pub(crate) async fn list_protocol_liquidity_moves(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<LiquidityMovesParams>,
) -> Result<Json<WindowedPageResponse<LiquidityMoveResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    let scope = LiquidityMoveScope::Protocol(protocol);
    let request = ListLiquidityMovesRequest::parse(params, scope)?;
    read_moves(&state, request, protocol).await
}

#[utoipa::path(
    get,
    path = "/api/pools/{pool}/liquidity-moves",
    params(LiquidityMovesParams),
    responses((
        status = 200,
        description = "A page of the pool's valued liquidity moves, in the order asked; \
                       empty while its protocol's liquidity does not cover the window whole.",
        body = WindowedPageResponse<LiquidityMoveResponse>
    ))
)]
pub(crate) async fn list_pool_liquidity_moves(
    State(state): State<AppState>,
    Path(pool): Path<String>,
    Query(params): Query<LiquidityMovesParams>,
) -> Result<Json<WindowedPageResponse<LiquidityMoveResponse>>, ApiError> {
    let scope = LiquidityMoveScope::Pool(parse_pool(&pool)?);
    let request = ListLiquidityMovesRequest::parse(params, scope)?;
    let pool = super::super::known_pool(&state, &pool).await?;
    read_moves(&state, request, pool.protocol).await
}

async fn read_moves(
    state: &AppState,
    request: ListLiquidityMovesRequest,
    protocol: Protocol,
) -> Result<Json<WindowedPageResponse<LiquidityMoveResponse>>, ApiError> {
    let measured = state
        .liquidity_move_service
        .list_liquidity_moves(
            request.window,
            request.list,
            protocol,
            request.order,
            request.cursor,
            request.limit,
        )
        .await?;
    Ok(Json(WindowedPageResponse::new(request.window, measured)?))
}
