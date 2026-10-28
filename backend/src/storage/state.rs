use sqlx::SqlitePool;

use crate::{lectures::rapla::rapla::RaplaClient, storage::storage};

#[derive(Clone)]
pub struct AppState {
    database: SqlitePool,
    rapla: RaplaClient,
}

impl AppState {
    pub fn from_database(database: SqlitePool) -> Self {
        Self {
            database,
            rapla: RaplaClient::new(),
        }
    }

    pub fn database(&self) -> &SqlitePool {
        &self.database
    }

    pub fn rapla(&self) -> &RaplaClient {
        &self.rapla
    }

    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let database = storage::connect().await?;
        let rapla = RaplaClient::new();
        let app_state = Self { database, rapla };

        println!("[backend] backend initialized successfully.");
        Ok(app_state)
    }
}
