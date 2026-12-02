use crate::application::TokenActivityRead;
use crate::http::{
    AppState,
    dto::{
        TokenActivityPageResponse,
        request::{ListTokenActivityRequest, TokenActivityParams},
    },
    error::ApiError,
};
use axum::{
    Json,
    extract::{Query, State},
};

#[utoipa::path(
    get,
    path = "/api/swaps/by-token",
    params(TokenActivityParams),
    responses((
        status = 200,
        description = "A page of tokens, the most traded first, every protocol summed.",
        body = TokenActivityPageResponse
    ))
)]
pub(crate) async fn list_swaps_by_token(
    State(state): State<AppState>,
    Query(params): Query<TokenActivityParams>,
) -> Result<Json<TokenActivityPageResponse>, ApiError> {
    let request = ListTokenActivityRequest::parse(params)?;
    match state
        .swap_activity_service
        .list_token_activity(request.window, request.cursor, request.limit)
        .await?
    {
        TokenActivityRead::Page(measured) => Ok(Json(TokenActivityPageResponse::new(
            request.window,
            measured,
        )?)),
        TokenActivityRead::CursorExpired => Err(ApiError::BadRequest(
            "`cursor` belongs to a ranking rewritten since: start again without it".to_string(),
        )),
    }
}
