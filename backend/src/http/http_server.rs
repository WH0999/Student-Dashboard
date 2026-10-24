use axum::{Router, routing::get};
use tokio::net::TcpListener;

async fn root() -> &'static str {
    "Student Dashboard API by Kristian & Julian"
}

pub async fn initalize() {
    let app = Router::new().route("/", get(root));

    let listener = TcpListener::bind("127.0.0.1:8081").await.unwrap();

    println!("HTTP Server listening on port 8081");

    axum::serve(listener, app).await.unwrap();
}
