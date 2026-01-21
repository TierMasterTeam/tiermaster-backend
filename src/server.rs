use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::{Router, http::{Method, StatusCode, header}};
use tower::ServiceBuilder;
use tower_cookies::CookieManagerLayer;
use tower_governor::{GovernorLayer, governor::GovernorConfig};
use tower_http::{cors::CorsLayer, timeout::TimeoutLayer};

use crate::{routes, state::AppState, websockets};


pub async fn init_server(state: AppState) {
    let state = Arc::new(state);

    let addr = format!("{}:{}", state.config().ip(), state.config().port());
    let app = Router::new()
        .nest("/api", routes::init())
        .nest("/ws", websockets::init(state.clone()))
        .layer(
            ServiceBuilder::new()
                .layer(GovernorLayer::new(GovernorConfig::default()))
                .layer(create_cors(state.config().dev_origin()))
                .layer(TimeoutLayer::with_status_code(
                    StatusCode::REQUEST_TIMEOUT,
                    Duration::from_secs(*state.config().request_timeout()))
                )
                .layer(CookieManagerLayer::new())
        )
        .with_state(state);
        
    
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap();

    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
        .await
        .unwrap();
}

fn create_cors(dev_origin: &Option<String>) -> CorsLayer {
    let mut origins = vec![
        "https://tiermaster.app".parse().unwrap(),
        "https://www.tiermaster.app".parse().unwrap(),
    ];

    if let Some(dev_origin) = dev_origin {
        origins.push(dev_origin.parse().unwrap());
    }
    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION,header::CONTENT_TYPE, header::ACCEPT,header::ORIGIN,])
        .allow_credentials(true)
        .max_age(Duration::from_secs(600))
}