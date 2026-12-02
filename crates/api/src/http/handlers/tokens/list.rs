use axum::{
    Json,
    extract::{Query, State},
};

use crate::http::{
    AppState,
    dto::{
        PageResponse, TokenResponse,
        request::{ListTokensRequest, TokensParams},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/tokens",
    params(TokensParams),
    responses((
        status = 200,
        description = "A page of tokens, the most recently first fetched first, each with its \
                       latest price.",
        body = PageResponse<TokenResponse>
    ))
)]
pub(crate) async fn list_tokens(
    State(state): State<AppState>,
    Query(params): Query<TokensParams>,
) -> Result<Json<PageResponse<TokenResponse>>, ApiError> {
    let request = ListTokensRequest::parse(params)?;
    let page = state
        .token_service
        .list_tokens(request.cursor, request.limit)
        .await?;
    Ok(Json(PageResponse::from_page(page)?))
}
