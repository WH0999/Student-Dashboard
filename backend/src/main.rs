use crate::http::http_server;

pub mod http;
pub mod profile;

#[tokio::main]
async fn main() {
    println!("[backend] setup backend ...");

    http_server::initalize().await;

    println!("[backend] ready")
}
