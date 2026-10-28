//! Day and ISO week schedule endpoints.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use chrono::NaiveDate;
use serde::Deserialize;

use crate::{
    lectures::{lecture::Lecture, schedule::Schedule},
    profile::Profile,
    storage::state::AppState,
};

/// Calendar date used to select a day or ISO week.
#[derive(Deserialize)]
pub struct ScheduleQuery {
    /// Date in `YYYY-MM-DD` form.
    pub date: NaiveDate,
}

type ApiResult<T> = Result<Json<T>, StatusCode>;

/// Returns lectures starting on the requested date for the profile course.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn get_day(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Query(query): Query<ScheduleQuery>,
) -> ApiResult<Vec<Lecture>> {
    let schedule = load_schedule(&state, id).await?;

    let lectures = schedule.for_day(query.date).into_iter().cloned().collect();

    Ok(Json(lectures))
}

/// Returns lectures in the requested ISO week for the profile course.
///
/// # Errors
///
/// Returns an HTTP error for rejected input, unavailable data or dependency failures.
pub async fn get_week(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Query(query): Query<ScheduleQuery>,
) -> ApiResult<Vec<Lecture>> {
    let schedule = load_schedule(&state, id).await?;

    let lectures = schedule.for_week(query.date).into_iter().cloned().collect();

    Ok(Json(lectures))
}

async fn load_schedule(state: &AppState, profile_id: i64) -> Result<Schedule, StatusCode> {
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

    Ok(Schedule::new(lectures))
}
