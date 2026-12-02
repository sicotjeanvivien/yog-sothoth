use axum::{
    Json,
    extract::{Path, Query, State},
};

use yog_core::domain::ClaimKind;

use crate::http::{
    AppState,
    dto::{ProtocolClaimBucketResponse, SeriesResponse, request::SeriesParams},
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/position-fee-claims/series",
    params(SeriesParams),
    responses((
        status = 200,
        description = "The fees the protocol's positions claimed by `interval`, valued, from the \
                       claims' coverage.",
        body = SeriesResponse<ProtocolClaimBucketResponse>
    ))
)]
pub(crate) async fn get_protocol_position_fee_claim_series(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<SeriesParams>,
) -> Result<Json<SeriesResponse<ProtocolClaimBucketResponse>>, ApiError> {
    super::super::list_claim_series(&state, &protocol, params, ClaimKind::PositionFee).await
}
