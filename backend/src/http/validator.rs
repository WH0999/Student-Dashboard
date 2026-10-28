//! Shared checks for subject membership in a profile course.

use axum::http::StatusCode;
use sqlx::SqlitePool;

use crate::profile::Profile;

/// Checks that a subject belongs to the course currently configured in the profile.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn validate_subject(
    database: &SqlitePool,
    profile_id: i64,
    subject_id: i64,
) -> Result<(), StatusCode> {
    let profile = Profile::load(database, profile_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let course_id = profile
        .rapla_course_id()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;

    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM subjects
            WHERE id = ? AND course_id = ?
        )",
    )
    .bind(subject_id)
    .bind(course_id)
    .fetch_one(database)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !exists {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(())
}
