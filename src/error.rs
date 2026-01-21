use axum::{http::StatusCode, response::{IntoResponse, Response}};
use anyhow::Error;
use validator::ValidationErrors;

pub type Result<T, E = AppError> = core::result::Result<T, E>;

pub enum AppError {
    NotFound(Error),
    InternalError(Error),
    Unauthorized(Error),
    BadRequest(Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::NotFound(error) => (StatusCode::NOT_FOUND, error.to_string()),
            AppError::InternalError(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()),
            AppError::Unauthorized(error) => (StatusCode::UNAUTHORIZED, error.to_string()),
            AppError::BadRequest(error) => (StatusCode::BAD_REQUEST, error.to_string()),
        }.into_response()
    }
}

impl<E> From<E> for AppError
where
    E: Into<Error>,
{
    fn from(err: E) -> Self {
        Self::InternalError(err.into())
    }
}

impl AppError {
    pub fn from_validation_error(err: ValidationErrors) -> Self {
        Self::BadRequest(err.into())
    }
}