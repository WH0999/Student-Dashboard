//! Profile creation, retrieval and replacement endpoints.

use std::sync::Arc;

use axum::{
    Json,
    extract::{
        Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::StatusCode,
};
use serde::Deserialize;

use crate::{http::error::ApiError, profile::Profile, storage::state::AppState};

/// Complete profile input; unknown JSON fields are rejected.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileInput {
    name: String,
    dhbw: String,
    course: String,
    home_station_id: String,
}

impl ProfileInput {
    fn validate(mut self) -> Result<Self, ApiError> {
        for (field, value) in [
            ("name", &mut self.name),
            ("dhbw", &mut self.dhbw),
            ("course", &mut self.course),
            ("home_station_id", &mut self.home_station_id),
        ] {
            *value = value.trim().to_owned();
            if value.is_empty() {
                return Err(ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "validation_error",
                    format!("{field} must not be empty"),
                ));
            }
        }
        Ok(self)
    }
}

fn input(body: Result<Json<ProfileInput>, JsonRejection>) -> Result<ProfileInput, ApiError> {
    body.map_err(|error| ApiError::new(error.status(), "invalid_json", error.body_text()))?
        .0
        .validate()
}

fn profile_id(path: Result<Path<i64>, PathRejection>) -> Result<i64, ApiError> {
    let Path(id) = path.map_err(|_| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_profile_id",
            "Profile ID must be a positive integer",
        )
    })?;
    if id <= 0 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_profile_id",
            "Profile ID must be a positive integer",
        ));
    }
    Ok(id)
}

/// Validates, trims and persists a new profile, returning HTTP 201.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn create_profile(
    State(state): State<Arc<AppState>>,
    body: Result<Json<ProfileInput>, JsonRejection>,
) -> Result<(StatusCode, Json<Profile>), ApiError> {
    let input = input(body)?;
    let profile = Profile::create(
        state.database(),
        &input.name,
        &input.dhbw,
        &input.course,
        &input.home_station_id,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(profile)))
}

/// Loads a profile using a positive integer path identifier.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn get_profile(
    State(state): State<Arc<AppState>>,
    path: Result<Path<i64>, PathRejection>,
) -> Result<Json<Profile>, ApiError> {
    let id = profile_id(path)?;
    let profile = Profile::load(state.database(), id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    Ok(Json(profile))
}

/// Lists all saved local profiles.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn get_profiles(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Profile>>, ApiError> {
    let profiles = Profile::all(state.database()).await?;
    Ok(Json(profiles))
}

/// Replaces all editable fields of an existing profile after validation.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn update_profile(
    State(state): State<Arc<AppState>>,
    path: Result<Path<i64>, PathRejection>,
    body: Result<Json<ProfileInput>, JsonRejection>,
) -> Result<Json<Profile>, ApiError> {
    let id = profile_id(path)?;
    let input = input(body)?;
    let profile = Profile::update(
        state.database(),
        id,
        &input.name,
        &input.dhbw,
        &input.course,
        &input.home_station_id,
    )
    .await?
    .ok_or_else(ApiError::not_found)?;
    Ok(Json(profile))
}
