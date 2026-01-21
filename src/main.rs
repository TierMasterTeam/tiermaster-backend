use crate::config::AppConfig;
use crate::database::init_db;
use crate::server::init_server;
use crate::state::AppState;
mod config;
mod common;
mod database;
mod error;
mod models;
mod routes;
mod server;
mod state;
mod utils;
mod websockets;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let config = AppConfig::load_from_env();
    let database = init_db(&config).await;
    let state = AppState::new(config, database);
    init_server(state).await;
}