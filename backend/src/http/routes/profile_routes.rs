use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

use crate::{profile::profile::Profile, storage::state::AppState};

#[derive(Deserialize)]
pub struct CreateProfileQuery {
    name: String,
    dhbw: String,
    course: String,
    home_station_id: String,
}

pub async fn create_profile(
    State(state): State<Arc<AppState>>,
    Query(query): Query<CreateProfileQuery>,
) -> Result<(StatusCode, Json<Profile>), StatusCode> {
    let profile = Profile::create(
        state.database(),
        &query.name,
        &query.dhbw,
        &query.course,
        &query.home_station_id,
    )
    .await
    .map_err(|err| match err {
        sqlx::Error::Database(db_err) if db_err.is_unique_violation() => StatusCode::CONFLICT,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    })?;

    Ok((StatusCode::CREATED, Json(profile)))
}

pub async fn get_profile(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<Json<Profile>, StatusCode> {
    let profile = Profile::load(state.database(), id)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })?;

    Ok(Json(profile.unwrap()))
}
