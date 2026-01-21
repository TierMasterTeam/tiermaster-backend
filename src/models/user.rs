use axum::{Json, response::IntoResponse};
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::utils::validators::validate_password;

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
)]
#[serde(rename_all="camelCase")]
pub struct User {
    #[serde(rename = "_id", alias = "id")]
    pub id: ObjectId,
    pub email: String,
    #[serde(alias = "password")]
    pub password_hash: String,
    pub username: String,
}

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
    Validate,
)]
#[serde(rename_all="camelCase")]
pub struct CreateUser {
    #[validate(email)]
    pub email: String,
    #[validate(length(min=12), custom(function="validate_password"))]
    pub password: String,
    #[validate(length(min=4, max=20))]
    pub username: String,
}

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
)]
#[serde(rename_all="camelCase")]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub username: String,
}

impl From<User> for UserResponse {
    fn from(value: User) -> Self {
        Self {
            id: value.id.to_string(),
            email: value.email,
            username: value.username,
        }
    }
}

impl IntoResponse for UserResponse {
    fn into_response(self) -> axum::response::Response {
        Json(self).into_response()
    }
}

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
)]
#[serde(rename_all="camelCase")]
pub struct PublicUserResponse {
    pub id: String,
    pub username: String,
}

impl From<User> for PublicUserResponse {
    fn from(value: User) -> Self {
        Self {
            id: value.id.to_string(),
            username: value.username,
        }
    }
}