use axum::extract::FromRequestParts;
use mongodb::bson::oid::ObjectId;

use crate::{error::AppError, state::{ArcState}, utils::auth::{get_token_from_parts, validate_access_token}};

pub struct AuthenticatedUser(pub ObjectId);

impl FromRequestParts<ArcState> for AuthenticatedUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &ArcState,
    ) -> Result<Self, Self::Rejection> {
        let auth = get_token_from_parts(parts)
            .await?;

        let id = validate_access_token(auth, state.config().jwt_secret())?;

        Ok(AuthenticatedUser(id))
    }
}