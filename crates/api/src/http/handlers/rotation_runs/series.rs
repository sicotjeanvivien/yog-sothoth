use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::http::{
    AppState,
    dto::{
        ProtocolRotationRunBucketResponse, RunSplitSeriesResponse,
        request::{SeriesParams, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/rotation-runs/series",
    params(SeriesParams),
    responses((
        status = 200,
        description = "The protocol's volume by `interval`, the window's own step by default (5 \
                       minutes over `1h`, an hour over `24h`, 6 hours over `7d`, a day over \
                       `30d`), split by its rotation runs.",
        body = RunSplitSeriesResponse<ProtocolRotationRunBucketResponse>
    ))
)]
pub(crate) async fn get_protocol_rotation_runs_series(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<SeriesParams>,
) -> Result<Json<RunSplitSeriesResponse<ProtocolRotationRunBucketResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    let (window, interval) = params.parse()?;
    let series = state
        .rotation_run_service
        .list_series(window, interval, protocol)
        .await?;
    Ok(Json(RunSplitSeriesResponse::new(
        window,
        interval,
        series.measured,
        series.split_since,
    )))
}
