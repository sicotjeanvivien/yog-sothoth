use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::http::{
    AppState,
    dto::{
        ProtocolPositionChangeBucketResponse, SeriesResponse,
        request::{SeriesParams, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/position-changes/series",
    params(SeriesParams),
    responses((
        status = 200,
        description = "The positions the protocol opened, locked, split and closed by `interval`, \
                       from the facts' coverage.",
        body = SeriesResponse<ProtocolPositionChangeBucketResponse>
    ))
)]
pub(crate) async fn get_protocol_position_change_series(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<SeriesParams>,
) -> Result<Json<SeriesResponse<ProtocolPositionChangeBucketResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    let (window, interval) = params.parse()?;
    let measured = state
        .position_change_counts_service
        .list_position_change_series(window, interval, protocol)
        .await?;
    Ok(Json(SeriesResponse::new(window, interval, measured)))
}
