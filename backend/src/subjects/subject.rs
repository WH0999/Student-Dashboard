use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};

use crate::lectures::lecture::Lecture;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Subject {
    id: i64,
    course_id: String,
    name: String,
    created_at: String,
}

impl Subject {
    pub async fn sync(
        database: &SqlitePool,
        course_id: &str,
        lectures: &[Lecture],
    ) -> Result<(), sqlx::Error> {
        let names: BTreeSet<&str> = lectures
            .iter()
            .map(|lecture| lecture.name().trim())
            .filter(|name| !name.is_empty())
            .collect();

        let mut transaction = database.begin().await?;

        for name in names {
            sqlx::query(
                "INSERT INTO subjects (course_id, name)
                 VALUES (?, ?)
                 ON CONFLICT(course_id, name) DO NOTHING",
            )
            .bind(course_id)
            .bind(name)
            .execute(&mut *transaction)
            .await?;
        }

        transaction.commit().await?;

        Ok(())
    }

    pub async fn load(database: &SqlitePool, id: i64) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>("SELECT * FROM subjects WHERE id = ?")
            .bind(id)
            .fetch_optional(database)
            .await
    }

    pub async fn all_for_course(
        database: &SqlitePool,
        course_id: &str,
    ) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>("SELECT * FROM subjects WHERE course_id = ? ORDER BY name")
            .bind(course_id)
            .fetch_all(database)
            .await
    }

    pub async fn create(
        database: &SqlitePool,
        course_id: &str,
        name: &str,
    ) -> Result<Self, sqlx::Error> {
        let id = sqlx::query("INSERT INTO subjects (course_id, name) VALUES (?, ?)")
            .bind(course_id)
            .bind(name)
            .execute(database)
            .await?
            .last_insert_rowid();

        Self::load(database, id)
            .await?
            .ok_or(sqlx::Error::RowNotFound)
    }

    pub fn id(&self) -> i64 {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}
