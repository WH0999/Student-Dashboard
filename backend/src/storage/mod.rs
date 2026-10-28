//! SQLite initialization and shared application state.

/// SQLite connection settings and migration execution.
pub mod database;
/// Shared database pool and upstream HTTP client.
pub mod state;
