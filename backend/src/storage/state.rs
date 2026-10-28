use sqlx::SqlitePool;

use crate::storage::storage;

#[derive(Clone)]
pub struct AppState {
    database: SqlitePool,
}

impl AppState {
    pub fn from_database(database: SqlitePool) -> Self {
        Self { database }
    }

    pub fn database(&self) -> &SqlitePool {
        &self.database
    }

    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let database = storage::connect().await?;
        let app_state = Self { database };

        println!("[backend] backend initialized successfully.");
        Ok(app_state)
    }
}
