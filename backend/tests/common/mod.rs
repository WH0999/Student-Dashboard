use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};

/// Each test gets its own database and runs the production migrations.
pub async fn database() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("create test database");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("run migrations");
    pool
}
