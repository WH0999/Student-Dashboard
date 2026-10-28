//! HTTP routing, request validation and error responses.

/// Structured error responses without database details.
pub mod error;
/// Router construction and local HTTP serving.
pub mod http_server;
/// HTTP handlers grouped by dashboard feature.
pub mod routes;
/// Shared checks for subject membership in a profile course.
pub mod validator;
