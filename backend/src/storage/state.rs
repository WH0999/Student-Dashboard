//! Shared database pool and upstream HTTP client.

use sqlx::SqlitePool;

use crate::{lectures::rapla::RaplaClient, storage::database};

/// Cloneable handles to the database pool and Rapla client.
#[derive(Clone)]
pub struct AppState {
    database: SqlitePool,
    rapla: RaplaClient,
}

impl AppState {
    /// Builds shared state around a caller-supplied, migrated database pool.
    pub fn from_database(database: SqlitePool) -> Self {
        Self {
            database,
            rapla: RaplaClient::new(),
        }
    }

    /// Borrows the shared SQLite connection pool.
    pub fn database(&self) -> &SqlitePool {
        &self.database
    }

    /// Borrows the reusable upstream client.
    pub fn rapla(&self) -> &RaplaClient {
        &self.rapla
    }

    /// Opens and migrates the local database, then constructs shared application state.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation or migration fails.
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let database = database::connect().await?;
        let app_state = Self::from_database(database);

        println!("[backend] backend initialized successfully.");
        Ok(app_state)
    }
}
