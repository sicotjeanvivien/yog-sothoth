use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::http::{
    AppState,
    dto::{
        PageResponse, TokenPriceResponse,
        request::{ListTokenPricesRequest, TokenPricesParams},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/tokens/{mint}/prices",
    params(TokenPricesParams),
    responses((
        status = 200,
        description = "A page of the token's prices over the window, the most recent first; \
                       the window ends at the first page.",
        body = PageResponse<TokenPriceResponse>
    ))
)]
pub(crate) async fn list_token_prices(
    State(state): State<AppState>,
    Path(mint): Path<String>,
    Query(params): Query<TokenPricesParams>,
) -> Result<Json<PageResponse<TokenPriceResponse>>, ApiError> {
    let request = ListTokenPricesRequest::parse(&mint, params)?;
    super::super::known_token(&state, request.mint).await?;
    let page = state
        .token_service
        .list_token_prices(&request.mint, request.window, request.cursor, request.limit)
        .await?;
    Ok(Json(PageResponse::from_page(page)?))
}
