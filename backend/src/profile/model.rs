//! Profile persistence and Rapla course identifier normalization.

use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, prelude::FromRow};

/// A persisted local profile with campus, course and home station.
#[derive(Serialize, Deserialize, FromRow)]
pub struct Profile {
    id: i64,
    name: String,
    dhbw: String,
    course: String,
    home_station_id: String,
}

impl Profile {
    /// Constructs an in-memory profile without validation or database writes.
    pub fn new(id: i64, name: &str, dhbw: &str, course: &str, home_station_id: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            dhbw: dhbw.to_string(),
            course: course.to_string(),
            home_station_id: home_station_id.to_string(),
        }
    }

    /// Loads a profile, returning `None` when the identifier does not exist.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
    pub async fn load(database: &SqlitePool, id: i64) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>("SELECT * FROM profiles WHERE id = ?")
            .bind(id)
            .fetch_optional(database)
            .await
    }

    /// Lists persisted profiles; no ordering is guaranteed.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
    pub async fn all(database: &SqlitePool) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>("SELECT * FROM profiles")
            .fetch_all(database)
            .await
    }

    /// Inserts supplied profile fields and returns the database-assigned identifier.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
    pub async fn create(
        database: &SqlitePool,
        name: &str,
        dhbw: &str,
        course: &str,
        home_station_id: &str,
    ) -> Result<Profile, sqlx::Error> {
        sqlx::query_as::<_, Profile>(
            r#"INSERT INTO profiles (name, dhbw, course, home_station_id)
                    VALUES (?, ?, ?, ?)
                    RETURNING id, name, dhbw, course, home_station_id"#,
        )
        .bind(name)
        .bind(dhbw)
        .bind(course)
        .bind(home_station_id)
        .fetch_one(database)
        .await
    }

    /// Replaces profile fields, returning `None` when the identifier does not exist.
    ///
    /// # Errors
    ///
    /// Returns an error if a database operation fails.
    pub async fn update(
        database: &SqlitePool,
        id: i64,
        name: &str,
        dhbw: &str,
        course: &str,
        home_station_id: &str,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>(
            "UPDATE profiles
             SET name = ?, dhbw = ?, course = ?, home_station_id = ?
             WHERE id = ?
             RETURNING id, name, dhbw, course, home_station_id",
        )
        .bind(name)
        .bind(dhbw)
        .bind(course)
        .bind(home_station_id)
        .bind(id)
        .fetch_optional(database)
        .await
    }

    /// Builds the Rapla course identifier, or returns `None` for an unknown campus.
    pub fn rapla_course_id(&self) -> Option<String> {
        let code = match self.dhbw().trim().to_lowercase().as_str() {
            "stuttgart" => "STG",
            "ravensburg" => "RV",
            "mosbach" => "MOS",
            "mannheim" => "MA",
            "karlsruhe" => "KA",
            "friedrichshafen" => "FN",
            "bad mergentheim" | "mergentheim" => "MGH",
            "villingen-schwenningen" => "VS",
            "heilbronn" => "HN",
            "heidenheim" => "HDH",
            "cas" | "center for advanced studies" => "CAS",
            "horb" => "HORB",
            "lörrach" | "loerrach" => "LÖR",
            _ => return None,
        };

        Some(format!("{}-{}", code, self.course.trim().to_uppercase()))
    }

    /// Borrows the display name without allocating.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Borrows the configured course name.
    pub fn course(&self) -> &str {
        &self.course
    }

    /// Borrows the configured campus name.
    pub fn dhbw(&self) -> &str {
        &self.dhbw
    }

    /// Borrows the home station identifier.
    pub fn home_station_id(&self) -> &str {
        &self.home_station_id
    }
}
