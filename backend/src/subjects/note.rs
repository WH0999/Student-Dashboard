//! Persistence for one Markdown note per profile and subject.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};

/// A profile-specific Markdown note with database timestamps.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    id: i64,
    subject_id: i64,
    profile_id: i64,
    content_md: String,
    created_at: String,
    updated_at: String,
}

impl Note {
    /// Loads a profile-specific subject note, or returns `None` if absent.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
    pub async fn load(
        database: &SqlitePool,
        profile_id: i64,
        subject_id: i64,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>(
            "SELECT * FROM notes
             WHERE profile_id = ? AND subject_id = ?",
        )
        .bind(profile_id)
        .bind(subject_id)
        .fetch_optional(database)
        .await
    }

    /// Upserts a profile-specific note while preserving its identifier and creation time.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
    pub async fn save(
        database: &SqlitePool,
        profile_id: i64,
        subject_id: i64,
        content_md: &str,
    ) -> Result<Self, sqlx::Error> {
        sqlx::query(
            "INSERT INTO notes (profile_id, subject_id, content_md)
             VALUES (?, ?, ?)
             ON CONFLICT(profile_id, subject_id)
             DO UPDATE SET
                content_md = excluded.content_md,
                updated_at = CURRENT_TIMESTAMP",
        )
        .bind(profile_id)
        .bind(subject_id)
        .bind(content_md)
        .execute(database)
        .await?;

        Self::load(database, profile_id, subject_id)
            .await?
            .ok_or(sqlx::Error::RowNotFound)
    }

    /// Deletes a profile-specific note and reports whether a row was removed.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
    pub async fn delete(
        database: &SqlitePool,
        profile_id: i64,
        subject_id: i64,
    ) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            "DELETE FROM notes
             WHERE profile_id = ? AND subject_id = ?",
        )
        .bind(profile_id)
        .bind(subject_id)
        .execute(database)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
