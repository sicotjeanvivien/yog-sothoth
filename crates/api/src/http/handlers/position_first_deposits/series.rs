use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::http::{
    AppState,
    dto::{
        ProtocolPositionFirstDepositsBucketResponse, SeriesResponse,
        request::{SeriesParams, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/position-first-deposits/series",
    params(SeriesParams),
    responses((
        status = 200,
        description = "The first deposits of the positions the protocol opened in a pool that \
                       already existed, in the last 30 days, by `interval`, valued, from their \
                       coverage.",
        body = SeriesResponse<ProtocolPositionFirstDepositsBucketResponse>
    ))
)]
pub(crate) async fn get_protocol_position_first_deposit_series(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<SeriesParams>,
) -> Result<Json<SeriesResponse<ProtocolPositionFirstDepositsBucketResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    let (window, interval) = params.parse()?;
    let measured = state
        .position_first_deposits_service
        .list_series(window, interval, protocol)
        .await?;
    Ok(Json(SeriesResponse::new(window, interval, measured)))
}
