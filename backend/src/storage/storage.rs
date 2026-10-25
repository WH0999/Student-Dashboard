use std::{str::FromStr, time::Duration};

use sqlx::{
    SqlitePool,
    migrate::MigrateError,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};

pub const PATH: &str = "sqlite://dashboard.db";

#[derive(Clone)]
pub struct AppState {
    database: SqlitePool,
}

impl AppState {
    pub fn database(&self) -> &SqlitePool {
        &self.database
    }

    pub async fn connect() -> Result<AppState, sqlx::Error> {
        let options = SqliteConnectOptions::from_str(PATH)?
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(Duration::from_secs(5));

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(5))
            .connect_with(options)
            .await?;

        let app_state = AppState { database: pool };

        println!("[backend] sqlite connected successfully.");
        Ok(app_state)
    }

    pub async fn initialize(&self) -> Result<(), MigrateError> {
        sqlx::migrate!("./migrations").run(self.database()).await?;
        println!("[backend] sqlite initialized successfully.");
        Ok(())
    }
}
