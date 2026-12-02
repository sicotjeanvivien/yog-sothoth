use crate::http::cursor::EventCollection;
use crate::http::{
    AppState,
    dto::{
        PageResponse, SwapEventResponse,
        request::{
            DayWindowParam, EventsParams, ListEventsRequest, WeekWindowParam, parse_pool,
            parse_protocol,
        },
    },
    error::ApiError,
};
use axum::{
    Json,
    extract::{Path, Query, State},
};
use yog_core::domain::EventScope;

#[utoipa::path(
    get,
    path = "/api/swaps",
    params(EventsParams<DayWindowParam>),
    responses((
        status = 200,
        description = "A page of every protocol's swaps over 24 hours at most, the most recent first; the window ends at the first page. A pool's swaps go back 7 days.",
        body = PageResponse<SwapEventResponse>
    ))
)]
pub(crate) async fn list_swaps(
    State(state): State<AppState>,
    Query(params): Query<EventsParams<DayWindowParam>>,
) -> Result<Json<PageResponse<SwapEventResponse>>, ApiError> {
    let request = ListEventsRequest::parse(params, EventCollection::Swaps, EventScope::All)?;
    list_event_page(&state, request).await
}

#[utoipa::path(
    get,
    path = "/api/protocols/{protocol}/swaps",
    params(EventsParams<DayWindowParam>),
    responses((
        status = 200,
        description = "A page of the protocol's swaps over 24 hours at most, the most recent first; the window ends at the first page. A pool's swaps go back 7 days.",
        body = PageResponse<SwapEventResponse>
    ))
)]
pub(crate) async fn list_protocol_swaps(
    State(state): State<AppState>,
    Path(protocol): Path<String>,
    Query(params): Query<EventsParams<DayWindowParam>>,
) -> Result<Json<PageResponse<SwapEventResponse>>, ApiError> {
    let protocol = parse_protocol(&protocol)?;
    let request = ListEventsRequest::parse(
        params,
        EventCollection::Swaps,
        EventScope::Protocol(protocol),
    )?;
    list_event_page(&state, request).await
}

#[utoipa::path(
    get,
    path = "/api/pools/{pool}/swaps",
    params(EventsParams<WeekWindowParam>),
    responses((
        status = 200,
        description = "A page of the pool's swaps, the most recent first; the window ends at the first page.",
        body = PageResponse<SwapEventResponse>
    ))
)]
pub(crate) async fn list_pool_swaps(
    State(state): State<AppState>,
    Path(pool): Path<String>,
    // ⚠️ Raw swaps are kept 7 days (migration 014): a longer window would read a week as more.
    Query(params): Query<EventsParams<WeekWindowParam>>,
) -> Result<Json<PageResponse<SwapEventResponse>>, ApiError> {
    let address = parse_pool(&pool)?;
    let request =
        ListEventsRequest::parse(params, EventCollection::Swaps, EventScope::Pool(address))?;
    super::super::known_pool(&state, &pool).await?;
    list_event_page(&state, request).await
}

async fn list_event_page(
    state: &AppState,
    request: ListEventsRequest,
) -> Result<Json<PageResponse<SwapEventResponse>>, ApiError> {
    let page = state
        .swap_event_service
        .list_events(request.scope, request.window, request.cursor, request.limit)
        .await?;
    Ok(Json(PageResponse::from_page(page)?))
}
