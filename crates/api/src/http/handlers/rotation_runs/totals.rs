use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::http::{
    AppState,
    dto::{
        ProtocolRotationRunTotalsResponse, TrancheWindowedResponse,
        request::{MeasureWindowParams, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/rotation-runs/totals",
    params(MeasureWindowParams),
    responses((
        status = 200,
        description = "The protocol's rotation runs started in the window, through the last \
                       tranche written; no row while not covered.",
        body = TrancheWindowedResponse<ProtocolRotationRunTotalsResponse>
    ))
)]
pub(crate) async fn get_protocol_rotation_run_totals(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<MeasureWindowParams>,
) -> Result<Json<TrancheWindowedResponse<ProtocolRotationRunTotalsResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    let window = params.window.into();
    let measured = state
        .rotation_run_service
        .get_totals(window, protocol)
        .await?;
    let measured = crate::application::Measured {
        period: measured.period,
        items: measured
            .items
            .into_iter()
            .map(|totals| ProtocolRotationRunTotalsResponse::new(protocol, totals))
            .collect::<Vec<_>>(),
    };
    Ok(Json(TrancheWindowedResponse::new(window, measured)))
}
