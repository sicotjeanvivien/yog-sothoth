use axum::{
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use tracing::{error, warn};

use crate::application::{CreatorBirthsError, CredentialKind, MovesError, RotationRunsError};
use crate::http::dto::response::{PROBLEM_CONTENT_TYPE, ProblemDetailsResponse};

/// API-level errors, served as RFC 9457 Problem Details. `Unavailable` is capacity or time
/// running out — `503` with `Retry-After`, not `500`; `Internal` is logged, never detailed.
#[derive(Debug)]
pub(crate) enum ApiError {
    BadRequest(String),
    /// No credential, or one that opens nothing; `401` with `WWW-Authenticate: Bearer` (RFC 6750).
    /// ⚠️ One message per kind, whatever the reason: it must not tell a revoked key from a forged one.
    Unauthorized(CredentialKind),
    NotFound(String),
    Unavailable(&'static str),
    Internal(String),
    /// What axum answered outside `ApiError` — an extractor's refusal, a wrong method — its
    /// status kept. A `5xx` is sent with its canonical reason only, never its text.
    Framework(StatusCode, String),
}

/// What `Retry-After` tells a refused client, in seconds: about the time a slot takes to free.
const RETRY_AFTER_SECS: &str = "5";

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, title, detail) = match self {
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, "Bad Request", msg),
            ApiError::Unauthorized(kind) => (
                StatusCode::UNAUTHORIZED,
                "Unauthorized",
                unauthorized_detail(kind).to_string(),
            ),
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, "Not Found", msg),
            ApiError::Unavailable(reason) => {
                // Expected under load, and one per refused request: `warn!`,
                // not `error!`, and never the underlying error text.
                warn!(reason, "request refused: over capacity");
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "Service Unavailable",
                    reason.to_string(),
                )
            }
            ApiError::Internal(msg) => {
                // Logged in full, never sent.
                error!(error = %msg, "internal API error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal Server Error",
                    "internal server error".to_string(),
                )
            }
            ApiError::Framework(status, text) => {
                let title = status.canonical_reason().unwrap_or("Error");
                let detail = if status.is_server_error() || text.is_empty() {
                    title.to_ascii_lowercase()
                } else {
                    text
                };
                (status, title, detail)
            }
        };

        let problem = ProblemDetailsResponse::generic(title, status.as_u16(), detail);

        // Not `axum::Json`: RFC 9457 needs its own content type.
        let body = serde_json::to_vec(&problem).expect("ProblemDetailsResponse always serialises");

        let mut response = (
            status,
            [(
                header::CONTENT_TYPE,
                HeaderValue::from_static(PROBLEM_CONTENT_TYPE),
            )],
            body,
        )
            .into_response();
        if status == StatusCode::UNAUTHORIZED {
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        if status == StatusCode::SERVICE_UNAVAILABLE {
            response.headers_mut().insert(
                header::RETRY_AFTER,
                HeaderValue::from_static(RETRY_AFTER_SECS),
            );
        }
        response
    }
}

/// Every repository error is `Internal` but a timeout — no connection, or a statement past its
/// `statement_timeout` — which is `Unavailable`. A not-found is the services' `Ok(None)`.
impl From<yog_core::RepositoryError> for ApiError {
    fn from(err: yog_core::RepositoryError) -> Self {
        match err {
            yog_core::RepositoryError::Timeout(detail) => {
                // The detail can name a statement: logged, not sent.
                warn!(error = %detail, "repository timeout");
                ApiError::Unavailable(TIMEOUT_REASON)
            }
            other => ApiError::Internal(other.to_string()),
        }
    }
}

impl From<RotationRunsError> for ApiError {
    fn from(err: RotationRunsError) -> Self {
        match err {
            RotationRunsError::Repository(err) => err.into(),
            RotationRunsError::CursorRefused => ApiError::BadRequest(
                "`cursor` was read more than an hour of tranches ago, or is forged: start again \
                 without it"
                    .to_string(),
            ),
        }
    }
}

impl From<MovesError> for ApiError {
    fn from(err: MovesError) -> Self {
        match err {
            MovesError::Repository(err) => err.into(),
            MovesError::CursorRefused => ApiError::BadRequest(
                "`cursor` belongs to another list, was read more than an hour of freezes or \
                 tranches ago, or is forged: start again without it"
                    .to_string(),
            ),
        }
    }
}

impl From<CreatorBirthsError> for ApiError {
    fn from(err: CreatorBirthsError) -> Self {
        match err {
            CreatorBirthsError::Repository(err) => err.into(),
            CreatorBirthsError::CursorRefused => ApiError::BadRequest(
                "`cursor` was read more than an hour of freezes or tranches ago, or is forged: \
                 start again without it"
                    .to_string(),
            ),
        }
    }
}

/// What a refused client is told it lacks, the same whatever the reason.
fn unauthorized_detail(kind: CredentialKind) -> &'static str {
    match kind {
        CredentialKind::ApiKey => {
            "a valid API key is required: send it as `Authorization: Bearer <key>`"
        }
        CredentialKind::Ticket => {
            "a valid ticket is required: request one at `POST /api/auth/tickets` with your API key"
        }
    }
}

/// What a client is told when the database ran out of time or connections.
const TIMEOUT_REASON: &str = "the database is over capacity; retry shortly";

#[cfg(test)]
#[path = "tests/error_tests.rs"]
mod tests;
