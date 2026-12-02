use axum::{
    Json,
    extract::{Path, Query, State},
};

use yog_core::domain::ClaimKind;

use crate::http::{
    AppState,
    dto::{ProtocolClaimTotalsResponse, WindowedResponse, request::MeasureWindowParams},
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/position-fee-claims/totals",
    params(MeasureWindowParams),
    responses((
        status = 200,
        description = "The fees the protocol's positions claimed over the window, valued; no row \
                       while its claims do not cover the window whole.",
        body = WindowedResponse<ProtocolClaimTotalsResponse>
    ))
)]
pub(crate) async fn get_protocol_position_fee_claim_totals(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<MeasureWindowParams>,
) -> Result<Json<WindowedResponse<ProtocolClaimTotalsResponse>>, ApiError> {
    super::super::get_claim_totals(&state, &protocol, params, ClaimKind::PositionFee).await
}
