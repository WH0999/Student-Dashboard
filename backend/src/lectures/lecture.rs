use chrono::{DateTime, FixedOffset, NaiveDate};
use serde::{Deserialize, Serialize};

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
    pub fn start_time(&self) -> &DateTime<FixedOffset> {
        &self.start_time
    }

    pub fn end_time(&self) -> &DateTime<FixedOffset> {
        &self.end_time
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn lecturer(&self) -> &Option<String> {
        &self.lecturer
    }

    pub fn rooms(&self) -> &[String] {
        &self.rooms
    }

    pub fn lecture_type(&self) -> &Option<String> {
        &self.lecture_type
    }

    pub fn course(&self) -> &Option<String> {
        &self.course
    }
}
