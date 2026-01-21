use std::sync::{Arc, RwLock};

use crate::{config::AppConfig, models::RoomStore};

#[derive(
    Debug,
    Clone,
    getset::Getters,
    derive_new::new
)]
#[getset(get = "pub")]  
pub struct AppState {
    config: AppConfig,
    database: mongodb::Database,
    #[new(default)]
    rooms: Arc<RwLock<RoomStore>>,
}

pub type ArcState = Arc<AppState>;