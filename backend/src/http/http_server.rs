use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};
use tokio::net::TcpListener;

use crate::{
    http::routes::profile_routes::{create_profile, get_profile, get_profiles, update_profile},
    storage::state::AppState,
};

pub struct HttpServer;

impl HttpServer {
    pub fn router(state: Arc<AppState>) -> Router {
        Router::new()
            .route("/", get(|| async { "Dashboard API by Kristian & Julian" }))
            .route("/profiles", post(create_profile).get(get_profiles))
            .route("/profiles/{id}", get(get_profile).put(update_profile))
            .route("/subjects", get(|| async {}))
            .route("/schedule", get(|| async {}))
            .route("/stations", get(|| async {}))
            .with_state(state)
    }

    pub async fn initialize(state: Arc<AppState>) -> std::io::Result<()> {
        let app = Self::router(state);

        let listener = TcpListener::bind("127.0.0.1:8081").await?;

        println!("HTTP Server listening on port 8081");

        axum::serve(listener, app).await
    }
}
