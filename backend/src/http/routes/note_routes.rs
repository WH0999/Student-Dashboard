//! Profile-scoped Markdown note endpoints.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use serde::Deserialize;

use crate::{http::validator::validate_subject, storage::state::AppState, subjects::note::Note};

/// Markdown content accepted when replacing a subject note.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteRequest {
    /// Markdown text; serialized as `contentMd`.
    pub content_md: String,
}

type ApiResult<T> = Result<T, StatusCode>;

/// Loads the selected profile note after checking subject course membership.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn get_note(
    State(state): State<Arc<AppState>>,
    Path((profile_id, subject_id)): Path<(i64, i64)>,
) -> ApiResult<Json<Note>> {
    validate_subject(state.database(), profile_id, subject_id).await?;

    let note = Note::load(state.database(), profile_id, subject_id)
        .await
        .map_err(|error| {
            eprintln!("Failed to load note: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(note))
}

/// Creates or replaces a Markdown note, limiting its content to 1,000,000 bytes.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn save_note(
    State(state): State<Arc<AppState>>,
    Path((profile_id, subject_id)): Path<(i64, i64)>,
    Json(input): Json<NoteRequest>,
) -> ApiResult<Json<Note>> {
    validate_subject(state.database(), profile_id, subject_id).await?;

    if input.content_md.len() > 1_000_000 {
        return Err(StatusCode::PAYLOAD_TOO_LARGE);
    }

    let note = Note::save(state.database(), profile_id, subject_id, &input.content_md)
        .await
        .map_err(|error| {
            eprintln!("Failed to save note: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(note))
}

/// Deletes the selected profile note after checking subject course membership.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn delete_note(
    State(state): State<Arc<AppState>>,
    Path((profile_id, subject_id)): Path<(i64, i64)>,
) -> ApiResult<StatusCode> {
    validate_subject(state.database(), profile_id, subject_id).await?;

    let deleted = Note::delete(state.database(), profile_id, subject_id)
        .await
        .map_err(|error| {
            eprintln!("Failed to delete note: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    if !deleted {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(StatusCode::NO_CONTENT)
}
