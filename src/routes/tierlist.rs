use anyhow::anyhow;
use axum::{Json, Router, extract::{Path, State}, response::IntoResponse, routing::{delete, get, post, put}};
use mongodb::bson::{Document, doc, oid::ObjectId, to_document};
use futures::StreamExt;
use validator::Validate;

use crate::{database::Collection, error::{AppError, Result}, models::{CreateTierlist, Tierlist, TierlistResponse, UpdateTierlist}, state::ArcState, utils::extractors::AuthenticatedUser};


pub fn tierlist_router() -> Router<ArcState> {
    Router::new()
        .route("/", get(get_tierlists))
        .route("/", post(create_tierlist))
        .route("/{id}", get(get_tierlist_by_id))
        .route("/{id}", delete(delete_tierlist_by_id))
        .route("/{id}", put(update_tierlist_by_id))
        .route("/user/{id}", get(get_tierlists_by_user_id))
}

async fn get_tierlists(State(state): State<ArcState>) -> impl IntoResponse {
    find_tierlists(state, doc! {}).await
}

async fn get_tierlist_by_id(
    Path(id): Path<ObjectId>,
    State(state): State<ArcState>,
) -> Result<impl IntoResponse> {
    let tierlist: TierlistResponse = Collection::Tierlists
        .get::<Tierlist>(state.database())
        .find_one(doc! {
            "_id": id
        })
        .await?
        .ok_or_else(|| AppError::NotFound(anyhow!("Tierlist with id {id} not found")))?
        .into();

    Ok(tierlist)
}

async fn get_tierlists_by_user_id(
    Path(id): Path<ObjectId>,
    State(state): State<ArcState>,
) -> impl IntoResponse {
    find_tierlists(state, doc! {
        "author": id
    }).await
}

async fn find_tierlists(state: ArcState, filter: Document) -> Result<impl IntoResponse> {
    let tierlists: Vec<TierlistResponse> = Collection::Tierlists
        .get::<Tierlist>(state.database())
        .find(filter)
        .await?
        .filter_map(|tierlist| async {
            tierlist.ok().map(TierlistResponse::from)
        })
        .collect()
        .await;

    Ok(Json(tierlists))
}

async fn create_tierlist(
    State(state): State<ArcState>,
    AuthenticatedUser(id): AuthenticatedUser,
    Json(mut tierlist): Json<CreateTierlist>,
) -> Result<impl IntoResponse> {
    tierlist.validate()
        .map_err(AppError::from_validation_error)?;

    tierlist.author = id;
    
    let id = Collection::Tierlists
        .get::<CreateTierlist>(state.database())
        .insert_one(&tierlist)
        .await?
        .inserted_id
        .as_object_id()
        .ok_or(anyhow!("Failed to retrieve tierlist id"))?;

    Ok(TierlistResponse {
        id: id.to_string(),
        ..tierlist.into()
    })
}

async fn update_tierlist_by_id(
    Path(id): Path<ObjectId>,
    State(state): State<ArcState>,
    AuthenticatedUser(user_id): AuthenticatedUser,
    Json(tierlist): Json<UpdateTierlist>,
) -> Result<impl IntoResponse> {
    tierlist.validate()
        .map_err(AppError::from_validation_error)?;

    let doc = to_document(&tierlist)?;

    Collection::Tierlists
        .get::<UpdateTierlist>(state.database())
        .update_one(
            doc! { 
                "_id": id,
                "author": user_id
            },
            doc! { "$set": doc},
        )
        .await?;

    Ok(())
}

async fn delete_tierlist_by_id(
    Path(id): Path<ObjectId>,
    State(state): State<ArcState>,
    AuthenticatedUser(user_id): AuthenticatedUser,
) -> Result<impl IntoResponse> {
    Collection::Tierlists
        .get::<Tierlist>(state.database())
        .delete_one(doc! {
            "_id": id,
            "author": user_id
        })
        .await?;

    Ok(())
}