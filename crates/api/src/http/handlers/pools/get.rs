use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::http::{
    AppState,
    dto::{
        PoolDetailResponse,
        request::{NoQuery, parse_pool},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/pools/{pool}",
    responses((
        status = 200,
        description = "The pool, its state now, and its protocol's properties.",
        body = PoolDetailResponse
    ))
)]
pub(crate) async fn get_pool(
    State(state): State<AppState>,
    Path(pool): Path<String>,
    _query: Query<NoQuery>,
) -> Result<Json<PoolDetailResponse>, ApiError> {
    let address = parse_pool(&pool)?;
    let detail = state
        .pool_service
        .get_pool(address)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("pool not found: {address}")))?;
    Ok(Json(detail.into()))
}
