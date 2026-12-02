use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::http::{
    AppState,
    dto::{
        ProtocolCatalogResponse,
        request::{NoQuery, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}",
    responses((
        status = 200,
        description = "The protocol's entry of the catalogue, observed or not.",
        body = ProtocolCatalogResponse
    ))
)]
pub(crate) async fn get_protocol(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    _query: Query<NoQuery>,
) -> Result<Json<ProtocolCatalogResponse>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    let entry = state
        .protocol_catalog_service
        .get_protocol(protocol)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("protocol not in the catalogue: {protocol}")))?;
    Ok(Json(entry.into()))
}
