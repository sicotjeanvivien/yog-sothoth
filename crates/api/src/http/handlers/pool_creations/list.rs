use axum::{
    Json,
    extract::{Path, Query, State},
};
use yog_core::domain::{EventScope, Protocol};

use crate::http::cursor::EventCollection;
use crate::http::{
    AppState,
    dto::{
        PageResponse, PoolCreationEventResponse,
        request::{EventsParams, ListEventsRequest, parse_protocol},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/pool-creations",
    params(EventsParams),
    responses((
        status = 200,
        description = "A page of every protocol's pool creations, the most recent first; the window ends at the first page.",
        body = PageResponse<PoolCreationEventResponse>
    ))
)]
pub(crate) async fn list_pool_creations(
    State(state): State<AppState>,
    Query(params): Query<EventsParams>,
) -> Result<Json<PageResponse<PoolCreationEventResponse>>, ApiError> {
    let request =
        ListEventsRequest::parse(params, EventCollection::PoolCreations, EventScope::All)?;
    list_event_page(&state, request, None).await
}

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/pool-creations",
    params(EventsParams),
    responses((
        status = 200,
        description = "A page of the protocol's pool creations, the most recent first; the window ends at the first page.",
        body = PageResponse<PoolCreationEventResponse>
    ))
)]
pub(crate) async fn list_protocol_pool_creations(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<EventsParams>,
) -> Result<Json<PageResponse<PoolCreationEventResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    let request = ListEventsRequest::parse(
        params,
        EventCollection::PoolCreations,
        EventScope::Protocol(protocol),
    )?;
    list_event_page(&state, request, Some(protocol)).await
}

async fn list_event_page(
    state: &AppState,
    request: ListEventsRequest,
    protocol: Option<Protocol>,
) -> Result<Json<PageResponse<PoolCreationEventResponse>>, ApiError> {
    let page = state
        .pool_creation_event_service
        .list_events(protocol, request.window, request.cursor, request.limit)
        .await?;
    Ok(Json(PageResponse::from_page(page)?))
}
