use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use serde::Deserialize;
use sqlx::SqlitePool;

use crate::{profile::profile::Profile, storage::state::AppState, subjects::link::SubjectLink};

#[derive(Debug, Deserialize)]
pub struct LinkRequest {
    pub title: String,
    pub url: String,
}

type ApiResult<T> = Result<T, StatusCode>;

async fn validate_subject(
    database: &SqlitePool,
    profile_id: i64,
    subject_id: i64,
) -> ApiResult<()> {
    let profile = Profile::load(database, profile_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let course_id = profile
        .parsed_id()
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

    let course_id = Profile::load(state.database(), profile_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?
        .parsed_id()
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)?;

    let belongs_to_course: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM subjects
            WHERE id = ? AND course_id = ?
        )",
    )
    .bind(existing.subject_id())
    .bind(course_id)
    .fetch_one(state.database())
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !belongs_to_course {
        return Err(StatusCode::NOT_FOUND);
    }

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
