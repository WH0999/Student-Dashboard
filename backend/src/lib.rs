//! Local dashboard backend with profile, schedule and subject persistence.
#![deny(missing_docs)]

/// HTTP routing, request validation and error responses.
pub mod http;
/// Lecture models, schedule filtering and Rapla integration.
pub mod lectures;
/// Local profiles and campus-specific course identifiers.
pub mod profile;
/// SQLite initialization and shared application state.
pub mod storage;
/// Subjects and profile-specific links and notes.
pub mod subjects;
