use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct SubjectLink {
    id: i64,
    subject_id: i64,
    profile_id: i64,
    title: String,
    url: String,
    created_at: String,
}

impl SubjectLink {
    pub fn id(&self) -> i64 {
        self.id
    }

    pub fn subject_id(&self) -> i64 {
        self.subject_id
    }

    pub async fn load(
        database: &SqlitePool,
        profile_id: i64,
        id: i64,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>(
            "SELECT * FROM subject_links
             WHERE id = ? AND profile_id = ?",
        )
        .bind(id)
        .bind(profile_id)
        .fetch_optional(database)
        .await
    }

    pub async fn all_for_subject(
        database: &SqlitePool,
        profile_id: i64,
        subject_id: i64,
    ) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>(
            "SELECT * FROM subject_links
             WHERE profile_id = ? AND subject_id = ?
             ORDER BY id",
        )
        .bind(profile_id)
        .bind(subject_id)
        .fetch_all(database)
        .await
    }

    pub async fn create(
        database: &SqlitePool,
        profile_id: i64,
        subject_id: i64,
        title: &str,
        url: &str,
    ) -> Result<Self, sqlx::Error> {
        let id = sqlx::query(
            "INSERT INTO subject_links
             (profile_id, subject_id, title, url)
             VALUES (?, ?, ?, ?)",
        )
        .bind(profile_id)
        .bind(subject_id)
        .bind(title)
        .bind(url)
        .execute(database)
        .await?
        .last_insert_rowid();

        Self::load(database, profile_id, id)
            .await?
            .ok_or(sqlx::Error::RowNotFound)
    }

    pub async fn update(
        database: &SqlitePool,
        profile_id: i64,
        id: i64,
        title: &str,
        url: &str,
    ) -> Result<Option<Self>, sqlx::Error> {
        let result = sqlx::query(
            "UPDATE subject_links
             SET title = ?, url = ?
             WHERE id = ? AND profile_id = ?",
        )
        .bind(title)
        .bind(url)
        .bind(id)
        .bind(profile_id)
        .execute(database)
        .await?;

        if result.rows_affected() == 0 {
            return Ok(None);
        }

        Self::load(database, profile_id, id).await
    }

    pub async fn delete(
        database: &SqlitePool,
        profile_id: i64,
        id: i64,
    ) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            "DELETE FROM subject_links
             WHERE id = ? AND profile_id = ?",
        )
        .bind(id)
        .bind(profile_id)
        .execute(database)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
