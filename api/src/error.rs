//! Errors a handler can't recover from.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::response;

/// An unexpected failure, such as the database being unreachable. It's
/// logged, and the client gets `{"success":false,"error":"server_error"}`
/// with status 500.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Google sign-in check: {0}")]
    Google(#[from] crate::google::GoogleError),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        tracing::error!(error = %self, "request failed");
        response::error_with_status(StatusCode::INTERNAL_SERVER_ERROR, "server_error")
    }
}

pub type AppResult<T = Response> = Result<T, AppError>;
