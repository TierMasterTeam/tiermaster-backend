use axum::{Json, response::IntoResponse};
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::models::{Card, Grade};

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
)]
#[serde(rename_all="camelCase")]
pub struct Tierlist {
    #[serde(rename = "_id", alias = "id")]
    pub id: ObjectId,
    pub author: ObjectId,
    pub name: String,
    pub cover_image: Option<String>,
    #[serde(default)]
    pub grades: Vec<Grade>,
    #[serde(default)]
    pub unranked_cards: Vec<Card>
}

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
)]
#[serde(rename_all="camelCase")]
pub struct TierlistResponse {
    pub id: String,
    pub author: String,
    pub name: String,
    pub cover_image: Option<String>,
    #[serde(default)]
    pub grades: Vec<Grade>,
    #[serde(default)]
    pub unranked_cards: Vec<Card>
}

impl From<Tierlist> for TierlistResponse {
    fn from(value: Tierlist) -> Self {
        Self {
            id: value.id.to_string(),
            author: value.author.to_string(),
            name: value.name,
            cover_image: value.cover_image,
            grades: value.grades,
            unranked_cards: value.unranked_cards,
        }
    }
}

impl From<CreateTierlist> for TierlistResponse {
    fn from(value: CreateTierlist) -> Self {
        Self {
            author: value.author.to_string(),
            name: value.name,
            cover_image: value.cover_image,
            grades: value.grades,
            unranked_cards: value.unranked_cards,
            ..Default::default()
        }
    }
}

impl IntoResponse for TierlistResponse {
    fn into_response(self) -> axum::response::Response {
        Json(self).into_response()
    }
}

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
    Validate
)]
#[serde(rename_all="camelCase")]
pub struct CreateTierlist {
    #[serde(skip_deserializing)]
    pub author: ObjectId,

    #[validate(length(min=4, max=20))]
    pub name: String,

    #[validate(url)]
    pub cover_image: Option<String>,

    #[serde(default)]
    #[validate(nested)]
    pub grades: Vec<Grade>,

    #[serde(default)]
    #[validate(nested)]
    pub unranked_cards: Vec<Card>
}

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
    Validate
)]
#[serde(rename_all="camelCase")]
pub struct UpdateTierlist {
    #[validate(length(min=4, max=20))]
    #[serde(skip_serializing_if="Option::is_none")]
    pub name: Option<String>,

    #[validate(url)]
    #[serde(skip_serializing_if="Option::is_none")]
    pub cover_image: Option<String>,

    #[serde(skip_serializing_if="Option::is_none")]
    #[validate(nested)]
    pub grades: Option<Vec<Grade>>,

    #[serde(skip_serializing_if="Option::is_none")]
    #[validate(nested)]
    pub unranked_cards: Option<Vec<Card>>,
}