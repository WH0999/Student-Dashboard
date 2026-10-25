use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};
use tokio::net::TcpListener;

use crate::{
    http::routes::profile_routes::{create_profile, get_profile},
    storage::state::AppState,
};

pub struct HttpServer;

impl HttpServer {
    pub async fn initialize(state: Arc<AppState>) -> std::io::Result<()> {
        let app = Router::new()
            .route("/", get(|| async { "Dashboard API by Kristian & Julian" }))
            .route("/profiles/create", post(create_profile))
            .route("/profiles/{id}", get(get_profile))
            .route("/subjects", get(|| async {}))
            .route("/schedule", get(|| async {}))
            .route("/stations", get(|| async {}))
            .with_state(state);

        let listener = TcpListener::bind("127.0.0.1:8081").await?;

        println!("HTTP Server listening on port 8081");

        axum::serve(listener, app).await
    }
}
