//! Profile-scoped subject link endpoints.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use serde::Deserialize;

use crate::{
    http::validator::validate_subject, storage::state::AppState, subjects::link::SubjectLink,
};

/// Editable link fields accepted as JSON.
#[derive(Debug, Deserialize)]
pub struct LinkRequest {
    /// Display title; handlers trim surrounding whitespace.
    pub title: String,
    /// Link target accepted by the link validation rules.
    pub url: String,
}

type ApiResult<T> = Result<T, StatusCode>;

fn validate_link(input: &LinkRequest) -> ApiResult<()> {
    let title = input.title.trim();
    let url = input.url.trim();

    if title.is_empty() || title.len() > 200 {
        return Err(StatusCode::BAD_REQUEST);
    }

    if url.is_empty() || url.len() > 2048 {
        return Err(StatusCode::BAD_REQUEST);
    }

    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(StatusCode::BAD_REQUEST);
    }

    Ok(())
}

/// Lists links for a subject after checking its course membership.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn get_links(
    State(state): State<Arc<AppState>>,
    Path((profile_id, subject_id)): Path<(i64, i64)>,
) -> ApiResult<Json<Vec<SubjectLink>>> {
    validate_subject(state.database(), profile_id, subject_id).await?;

    let links = SubjectLink::all_for_subject(state.database(), profile_id, subject_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(links))
}

/// Validates and creates a trimmed link owned by the selected profile.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn create_link(
    State(state): State<Arc<AppState>>,
    Path((profile_id, subject_id)): Path<(i64, i64)>,
    Json(input): Json<LinkRequest>,
) -> ApiResult<(StatusCode, Json<SubjectLink>)> {
    validate_link(&input)?;

    validate_subject(state.database(), profile_id, subject_id).await?;

    let link = SubjectLink::create(
        state.database(),
        profile_id,
        subject_id,
        input.title.trim(),
        input.url.trim(),
    )
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok((StatusCode::CREATED, Json(link)))
}

/// Replaces a profile-owned link after checking its subject course.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn update_link(
    State(state): State<Arc<AppState>>,
    Path((profile_id, link_id)): Path<(i64, i64)>,
    Json(input): Json<LinkRequest>,
) -> ApiResult<Json<SubjectLink>> {
    validate_link(&input)?;

    let existing = SubjectLink::load(state.database(), profile_id, link_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    validate_subject(state.database(), profile_id, existing.subject_id()).await?;

    let updated = SubjectLink::update(
        state.database(),
        profile_id,
        link_id,
        input.title.trim(),
        input.url.trim(),
    )
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(updated))
}

/// Deletes a profile-owned link after checking its subject course.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn delete_link(
    State(state): State<Arc<AppState>>,
    Path((profile_id, link_id)): Path<(i64, i64)>,
) -> ApiResult<StatusCode> {
    let existing = SubjectLink::load(state.database(), profile_id, link_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    validate_subject(state.database(), profile_id, existing.subject_id()).await?;

    let deleted = SubjectLink::delete(state.database(), profile_id, link_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !deleted {
        return Err(StatusCode::NOT_FOUND);
    }

    Ok(StatusCode::NO_CONTENT)
}
