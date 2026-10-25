use crate::{http::http_server::HttpServer, storage::storage::AppState};

pub mod http;
pub mod profile;
pub mod storage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("[backend] setup backend ...");

    let app_state = AppState::connect().await?;
    app_state.initialize().await?;
    HttpServer::initialize(app_state).await?;

    println!("[backend] ready");
    Ok(())
}
