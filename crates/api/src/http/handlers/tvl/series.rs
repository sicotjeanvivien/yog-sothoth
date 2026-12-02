use axum::{
    Json,
    extract::{Path, Query, State},
};
use yog_core::domain::Protocol;

use crate::application::SeriesInterval;
use crate::http::{
    AppState,
    dto::{
        ProtocolTvlResponse, SeriesResponse,
        request::{ReadingSeriesParams, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/tvl/series",
    params(ReadingSeriesParams),
    responses((
        status = 200,
        description = "Each protocol's TVL reading of every hour measured, from the window's start.",
        body = SeriesResponse<ProtocolTvlResponse>
    ))
)]
pub(crate) async fn get_tvl_series(
    State(state): State<AppState>,
    Query(params): Query<ReadingSeriesParams>,
) -> Result<Json<SeriesResponse<ProtocolTvlResponse>>, ApiError> {
    list_readings(&state, params, None).await
}

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/tvl/series",
    params(ReadingSeriesParams),
    responses((
        status = 200,
        description = "The protocol's TVL reading of every hour measured, from the window's start.",
        body = SeriesResponse<ProtocolTvlResponse>
    ))
)]
pub(crate) async fn get_protocol_tvl_series(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<ReadingSeriesParams>,
) -> Result<Json<SeriesResponse<ProtocolTvlResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    list_readings(&state, params, Some(protocol)).await
}

async fn list_readings(
    state: &AppState,
    params: ReadingSeriesParams,
    protocol: Option<Protocol>,
) -> Result<Json<SeriesResponse<ProtocolTvlResponse>>, ApiError> {
    let window = params.window.into();
    let interval = params
        .interval
        .map_or(SeriesInterval::Hour, SeriesInterval::from);
    let measured = state
        .protocol_tvl_service
        .list_tvl_hourly(window, protocol)
        .await?;
    Ok(Json(SeriesResponse::new(window, interval, measured)))
}
