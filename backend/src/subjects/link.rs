//! Persistence for profile-specific subject links.

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};

/// A saved link owned by one profile and associated with one subject.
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
    /// Returns the database-assigned identifier.
    pub fn id(&self) -> i64 {
        self.id
    }

    /// Returns the associated subject identifier.
    pub fn subject_id(&self) -> i64 {
        self.subject_id
    }

    /// Loads a link only when it belongs to the supplied profile.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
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

    /// Lists one profile's links for a subject, ordered by identifier.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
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

    /// Persists a link; callers must validate its URL and subject course membership.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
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

    /// Updates a profile-owned link, returning `None` if no matching row exists.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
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

    /// Deletes a profile-owned link and reports whether a row was removed.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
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
