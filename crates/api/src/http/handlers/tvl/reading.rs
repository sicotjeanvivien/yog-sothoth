use axum::{
    Json,
    extract::{Path, Query, State},
};
use yog_core::domain::Protocol;

use crate::http::{
    AppState,
    dto::{
        ProtocolTvlResponse, ReadingResponse,
        request::{NoQuery, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/tvl",
    responses((
        status = 200,
        description = "Each protocol's last TVL reading at or before `asOf`, its instant said.",
        body = ReadingResponse<ProtocolTvlResponse>
    ))
)]
pub(crate) async fn get_tvl(
    State(state): State<AppState>,
    _query: Query<NoQuery>,
) -> Result<Json<ReadingResponse<ProtocolTvlResponse>>, ApiError> {
    get_latest(&state, None).await
}

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/tvl",
    responses((
        status = 200,
        description = "The protocol's last TVL reading at or before `asOf`, its instant said.",
        body = ReadingResponse<ProtocolTvlResponse>
    ))
)]
pub(crate) async fn get_protocol_tvl_reading(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    _query: Query<NoQuery>,
) -> Result<Json<ReadingResponse<ProtocolTvlResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    get_latest(&state, Some(protocol)).await
}

async fn get_latest(
    state: &AppState,
    protocol: Option<Protocol>,
) -> Result<Json<ReadingResponse<ProtocolTvlResponse>>, ApiError> {
    let measured = state.protocol_tvl_service.get_tvl(protocol).await?;
    Ok(Json(ReadingResponse::new(measured)))
}
