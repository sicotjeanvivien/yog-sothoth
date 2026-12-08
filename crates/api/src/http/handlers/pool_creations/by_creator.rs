use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::http::{
    AppState,
    dto::{
        CreatorBirthsResponse, WindowedPageResponse,
        request::{CreatorBirthsParams, ListCreatorBirthsRequest, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/pool-creations/by-creator",
    params(CreatorBirthsParams),
    responses((
        status = 200,
        description = "A page of the protocol's creators of pools over the window, the most pools \
                       first, each with its pools by the lock put on them at birth; empty while \
                       not covered.",
        body = WindowedPageResponse<CreatorBirthsResponse>
    ))
)]
pub(crate) async fn list_protocol_pool_creations_by_creator(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<CreatorBirthsParams>,
) -> Result<Json<WindowedPageResponse<CreatorBirthsResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    let request = ListCreatorBirthsRequest::parse(params, protocol)?;
    let measured = state
        .pool_creations_service
        .list_creator_births(request.window, protocol, request.cursor, request.limit)
        .await?;
    Ok(Json(WindowedPageResponse::new(request.window, measured)?))
}
