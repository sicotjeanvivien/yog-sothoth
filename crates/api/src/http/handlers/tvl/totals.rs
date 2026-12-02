use axum::{
    Json,
    extract::{Path, Query, State},
};
use yog_core::domain::Protocol;

use crate::http::{
    AppState,
    dto::{
        ProtocolTvlChangeResponse, TvlTotalsResponse,
        request::{MeasureWindowParams, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/tvl/totals",
    params(MeasureWindowParams),
    responses((
        status = 200,
        description = "Each protocol's last TVL reading, the one a window before it, and the \
                       change without the pools discovered in the window; over `1h`, the last \
                       reading alone, at the close of the last frozen hour.",
        body = TvlTotalsResponse<ProtocolTvlChangeResponse>
    ))
)]
pub(crate) async fn get_tvl_totals(
    State(state): State<AppState>,
    Query(params): Query<MeasureWindowParams>,
) -> Result<Json<TvlTotalsResponse<ProtocolTvlChangeResponse>>, ApiError> {
    get_change(&state, params, None).await
}

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/tvl/totals",
    params(MeasureWindowParams),
    responses((
        status = 200,
        description = "The protocol's last TVL reading, the one a window before it, and the \
                       change without the pools discovered in the window; over `1h`, the last \
                       reading alone, at the close of the last frozen hour.",
        body = TvlTotalsResponse<ProtocolTvlChangeResponse>
    ))
)]
pub(crate) async fn get_protocol_tvl_totals(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<MeasureWindowParams>,
) -> Result<Json<TvlTotalsResponse<ProtocolTvlChangeResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    get_change(&state, params, Some(protocol)).await
}

async fn get_change(
    state: &AppState,
    params: MeasureWindowParams,
    protocol: Option<Protocol>,
) -> Result<Json<TvlTotalsResponse<ProtocolTvlChangeResponse>>, ApiError> {
    let window = params.window.into();
    let measured = state
        .protocol_tvl_service
        .get_tvl_change(window, protocol)
        .await?;
    Ok(Json(TvlTotalsResponse::new(window, measured)))
}
