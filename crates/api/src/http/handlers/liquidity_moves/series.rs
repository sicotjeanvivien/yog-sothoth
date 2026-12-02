use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::http::{
    AppState,
    dto::{
        ProtocolLiquidityFlowsBucketResponse, SeriesResponse,
        request::{SeriesParams, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/liquidity-moves/series",
    params(SeriesParams),
    responses((
        status = 200,
        description = "The protocol's liquidity created, added and removed, by `interval`, the \
                       window's own step by default: 5 minutes over `1h`, an hour over `24h`, 6 \
                       hours over `7d`, a day over `30d`.",
        body = SeriesResponse<ProtocolLiquidityFlowsBucketResponse>
    ))
)]
pub(crate) async fn get_protocol_liquidity_moves_series(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<SeriesParams>,
) -> Result<Json<SeriesResponse<ProtocolLiquidityFlowsBucketResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    let (window, interval) = params.parse()?;
    let measured = state
        .liquidity_move_service
        .list_liquidity_series(window, interval, protocol)
        .await?;
    Ok(Json(SeriesResponse::new(window, interval, measured)))
}
