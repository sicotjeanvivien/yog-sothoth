use axum::{
    Json,
    extract::{Query, State},
};

use crate::http::{
    AppState,
    dto::{
        ProtocolCatalogPageResponse,
        request::{ListProtocolsRequest, ProtocolsParams},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols",
    params(ProtocolsParams),
    responses((
        status = 200,
        description = "A page of every protocol of the domain, observed or not.",
        body = ProtocolCatalogPageResponse
    ))
)]
pub(crate) async fn list_protocols(
    State(state): State<AppState>,
    Query(params): Query<ProtocolsParams>,
) -> Result<Json<ProtocolCatalogPageResponse>, ApiError> {
    let request = ListProtocolsRequest::parse(params)?;
    let (page, pools_seen) = state
        .protocol_catalog_service
        .list_page(request.after, request.limit)
        .await?;
    Ok(Json(ProtocolCatalogPageResponse::new(page, pools_seen)?))
}
