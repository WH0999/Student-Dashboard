//! Router construction and local HTTP serving.

use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post, put},
};
use tokio::net::TcpListener;

use crate::{
    http::routes::{
        link_routes::{create_link, delete_link, get_links, update_link},
        note_routes::{delete_note, get_note, save_note},
        profile_routes::{create_profile, get_profile, get_profiles, update_profile},
        schedule_routes::{get_day, get_week},
        subject_routes::get_subjects,
    },
    storage::state::AppState,
};

/// Builds the dashboard router and serves it on the loopback interface.
pub struct HttpServer;

impl HttpServer {
    /// Builds all API routes without opening a network listener.
    pub fn router(state: Arc<AppState>) -> Router {
        Router::new()
            .route("/", get(|| async { "Dashboard API by Kristian & Julian" }))
            .route("/profiles", post(create_profile).get(get_profiles))
            .route("/profiles/{id}", get(get_profile).put(update_profile))
            .route("/profiles/{id}/schedule/day", get(get_day))
            .route("/profiles/{id}/schedule/week", get(get_week))
            .route("/profiles/{id}/subjects", get(get_subjects))
            .route(
                "/profiles/{id}/subjects/{subject_id}/links",
                get(get_links).post(create_link),
            )
            .route(
                "/profiles/{id}/links/{link_id}",
                put(update_link).delete(delete_link),
            )
            .route(
                "/profiles/{id}/subjects/{subject_id}/notes",
                get(get_note).put(save_note).delete(delete_note),
            )
            .with_state(state)
    }

    /// Serves the API on `127.0.0.1:8081` until serving stops.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
    pub async fn initialize(state: Arc<AppState>) -> std::io::Result<()> {
        let app = Self::router(state);

        let listener = TcpListener::bind("127.0.0.1:8081").await?;

        println!("HTTP Server listening on port 8081");

        axum::serve(listener, app).await
    }
}
