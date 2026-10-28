//! Lecture data received from Rapla.

use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

/// A lecture with its upstream time offset and optional metadata.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Lecture {
    start_time: DateTime<FixedOffset>,
    end_time: DateTime<FixedOffset>,
    name: String,

    #[serde(default)]
    lecturer: Option<String>,

    #[serde(default)]
    rooms: Vec<String>,

    #[serde(default, rename = "type")]
    lecture_type: Option<String>,

    #[serde(default)]
    course: Option<String>,
}

impl Lecture {
    /// Borrows the start time, preserving the upstream UTC offset.
    pub fn start_time(&self) -> &DateTime<FixedOffset> {
        &self.start_time
    }

    /// Borrows the end time, preserving the upstream UTC offset.
    pub fn end_time(&self) -> &DateTime<FixedOffset> {
        &self.end_time
    }

    /// Borrows the display name without allocating.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Borrows the lecturer name when supplied by Rapla.
    pub fn lecturer(&self) -> Option<&str> {
        self.lecturer.as_deref()
    }

    /// Borrows the room names without exposing the underlying vector.
    pub fn rooms(&self) -> &[String] {
        &self.rooms
    }

    /// Borrows the lecture category when supplied by Rapla.
    pub fn lecture_type(&self) -> Option<&str> {
        self.lecture_type.as_deref()
    }

    /// Borrows the upstream course name when present.
    pub fn course(&self) -> Option<&str> {
        self.course.as_deref()
    }
}
