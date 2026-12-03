use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::application::Measured;
use crate::http::{
    AppState,
    dto::{
        ProtocolPositionFirstDepositsResponse, WindowedResponse,
        request::{MeasureWindowParams, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/position-first-deposits/totals",
    params(MeasureWindowParams),
    responses((
        status = 200,
        description = "The first deposits of the positions the protocol opened in a pool that \
                       already existed, in the last 30 days, over the window, valued; no row \
                       while they do not cover the window whole.",
        body = WindowedResponse<ProtocolPositionFirstDepositsResponse>
    ))
)]
pub(crate) async fn get_protocol_position_first_deposit_totals(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<MeasureWindowParams>,
) -> Result<Json<WindowedResponse<ProtocolPositionFirstDepositsResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    let window = params.window.into();
    let measured = state
        .position_first_deposits_service
        .get_totals(window, protocol)
        .await?;
    let measured = Measured {
        period: measured.period,
        items: measured
            .items
            .into_iter()
            .map(|totals| ProtocolPositionFirstDepositsResponse::new(protocol, totals))
            .collect::<Vec<_>>(),
    };
    Ok(Json(WindowedResponse::new(window, measured)))
}
