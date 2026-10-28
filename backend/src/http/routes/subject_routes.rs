//! Subject synchronization and retrieval endpoints.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{profile::Profile, storage::state::AppState, subjects::subject::Subject};

/// Fetches course lectures, synchronizes subject names and lists saved subjects.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn get_subjects(
    State(state): State<Arc<AppState>>,
    Path(profile_id): Path<i64>,
) -> Result<Json<Vec<Subject>>, StatusCode> {
    let profile = Profile::load(state.database(), profile_id)
        .await
        .map_err(|error| {
            eprintln!("Database error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::NOT_FOUND)?;

    let course_id = profile
        .rapla_course_id()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;

    let lectures = state.rapla().lectures(&course_id).await.map_err(|error| {
        eprintln!("Rapla API error: {error}");
        StatusCode::BAD_GATEWAY
    })?;

    Subject::sync(state.database(), &course_id, &lectures)
        .await
        .map_err(|error| {
            eprintln!("Subject sync error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let subjects = Subject::all_for_course(state.database(), &course_id)
        .await
        .map_err(|error| {
            eprintln!("Database error: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(subjects))
}
