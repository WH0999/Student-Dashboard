use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, prelude::FromRow};

#[derive(Serialize, Deserialize, FromRow)]
pub struct Profile {
    id: i64,
    name: String,
    dhbw: String,
    course: String,
    home_station_id: String,
}

impl Profile {
    pub fn new(id: i64, name: &str, dhbw: &str, course: &str, home_station_id: &str) -> Self {
        Self {
            id: id,
            name: name.to_string(),
            dhbw: dhbw.to_string(),
            course: course.to_string(),
            home_station_id: home_station_id.to_string(),
        }
    }

    pub async fn load(database: &SqlitePool, id: i64) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>("SELECT * FROM profiles WHERE id = ?")
            .bind(id)
            .fetch_optional(database)
            .await
    }

    pub async fn all(database: &SqlitePool) -> Result<Vec<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>("SELECT * FROM profiles")
            .fetch_all(database)
            .await
    }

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

    pub async fn update(
        database: &SqlitePool,
        id: i64,
        name: &str,
        dhbw: &str,
        course: &str,
        home_station_id: &str,
    ) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>(
            "UPDATE profiles SET name = ?, dhbw = ?, course = ?, home_station_id = ? WHERE id = ? RETURNING id, name, dhbw, course, home_station_id",
        )
        .bind(name)
        .bind(dhbw)
        .bind(course)
        .bind(home_station_id)
        .bind(id)
        .fetch_optional(database)
        .await
    }
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn course(&self) -> &str {
        &self.course
    }

    pub fn dhbw(&self) -> &str {
        &self.dhbw
    }

    pub fn hone_station_id(&self) -> &str {
        &self.home_station_id
    }
}
