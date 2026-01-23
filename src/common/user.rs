use anyhow::anyhow;
use mongodb::{Database, bson::{doc, oid::ObjectId}};

use crate::{database::Collection, error::{AppError, Result}, models::User};

pub trait UserCommon {
    async fn get_user_by_id(&self, id: ObjectId) -> Result<User>;
}

impl UserCommon for Database {
    async fn get_user_by_id(&self, id: ObjectId) -> Result<User> {
        let user = Collection::Users
            .get::<User>(self)
            .find_one(doc! {
                "_id": id
            })
            .await?
            .ok_or_else(|| AppError::NotFound(anyhow!("User with id {id} not found")))?;

        Ok(user)
    }
}