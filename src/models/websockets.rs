use std::collections::HashMap;

use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

use crate::models::{Tierlist};

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
)]
#[serde(rename_all="camelCase")]
pub struct JoinData {
    pub tierlist_id: ObjectId,
}

pub type RoomStore = HashMap<String, Room>;

#[derive(
    Debug, Clone, Default, PartialEq,
    Serialize, Deserialize,
    derive_new::new,
)]
#[serde(rename_all="camelCase")]
pub struct Room {
    pub tierlist: Tierlist,
}