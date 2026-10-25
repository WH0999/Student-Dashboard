use std::sync::Arc;

use crate::{http::http_server::HttpServer, storage::state::AppState};

pub mod http;
pub mod profile;
pub mod storage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("[backend] setup backend ...");

    let app_state = Arc::new(AppState::new().await?);
    HttpServer::initialize(Arc::clone(&app_state)).await?;

    println!("[backend] ready");
    Ok(())
}
