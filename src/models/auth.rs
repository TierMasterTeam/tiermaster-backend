use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
)]
#[serde(rename_all="camelCase")]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub iat: usize,
}

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
)]
#[serde(rename_all="camelCase")]
pub struct LoginCredentials {
    pub email: String,
    pub password: String
}

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
)]
#[serde(rename_all="camelCase")]
pub struct RefreshToken {
    pub refresh: String,
    pub user_id: ObjectId,
    pub expires_at: i64,
}