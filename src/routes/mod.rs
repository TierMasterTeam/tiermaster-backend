mod tierlist;
mod auth;

use axum::{Router, routing::get};

use crate::state::ArcState;
use tierlist::tierlist_router;
use auth::auth_router;

pub fn init() -> Router<ArcState> {
    Router::new()
        .route("/", get(|| async {
            let version = env!("CARGO_PKG_VERSION");
            format!("Welcome to TierMaster's API\nAPI Version: {version}")
        }))
        .nest("/tierlist", tierlist_router())
        .merge(auth_router())
}