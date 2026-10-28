//! Lecture models, schedule filtering and Rapla integration.

/// Lecture data received from Rapla.
pub mod lecture;
/// HTTP client for the Rapla lecture service.
pub mod rapla;
/// Borrowed, chronologically ordered views of lecture collections.
pub mod schedule;
