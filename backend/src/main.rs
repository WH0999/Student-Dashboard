//! Starts the local dashboard backend and propagates startup failures.

use std::sync::Arc;

use backend::{http::http_server::HttpServer, storage::state::AppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("[backend] setup backend ...");

    let app_state = Arc::new(AppState::new().await?);
    HttpServer::initialize(app_state).await?;
    Ok(())
}
