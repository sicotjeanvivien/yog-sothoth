use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::http::{
    AppState,
    dto::{
        TokenResponse,
        request::{GetTokenRequest, NoQuery},
    },
    error::ApiError,
};

#[utoipa::path(
    get,
    path = "/api/tokens/{mint}",
    responses((
        status = 200,
        description = "The token, with its latest price.",
        body = TokenResponse
    ))
)]
pub(crate) async fn get_token(
    State(state): State<AppState>,
    Path(mint): Path<String>,
    _query: Query<NoQuery>,
) -> Result<Json<TokenResponse>, ApiError> {
    let request = GetTokenRequest::parse(mint)?;

    let agg: crate::application::TokenAggregate = state
        .token_service
        .get_token(&request.mint)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("token not found: {}", request.mint)))?;

    Ok(Json(TokenResponse::new(agg.metadata, agg.price)))
}
