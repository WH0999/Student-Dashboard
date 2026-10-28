//! HTTP handlers grouped by dashboard feature.

/// Profile-scoped subject link endpoints.
pub mod link_routes;
/// Profile-scoped Markdown note endpoints.
pub mod note_routes;
/// Profile creation, retrieval and replacement endpoints.
pub mod profile_routes;
/// Day and ISO week schedule endpoints.
pub mod schedule_routes;
/// Subject synchronization and retrieval endpoints.
pub mod subject_routes;
