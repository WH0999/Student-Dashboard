use chrono::{Datelike, NaiveDate};

use crate::lectures::lecture::Lecture;

pub struct Schedule {
    lectures: Vec<Lecture>,
}

impl Schedule {
    pub fn new(lectures: Vec<Lecture>) -> Self {
        Self { lectures }
    }

    pub fn lectures(&self) -> &Vec<Lecture> {
        &self.lectures
    }

    pub fn for_day(&self, date: NaiveDate) -> Vec<&Lecture> {
        let mut lectures: Vec<&Lecture> = self
            .lectures
            .iter()
            .filter(|lecture| lecture.start_time().date_naive() == date)
            .collect();

        lectures.sort_by_key(|lecture| lecture.start_time());
        lectures
    }

    pub fn for_week(&self, date: NaiveDate) -> Vec<&Lecture> {
        let mut lectures: Vec<&Lecture> = self
            .lectures
            .iter()
            .filter(|lecture| lecture.start_time().iso_week() == date.iso_week())
            .collect();
        lectures.sort_by_key(|lecture| lecture.start_time());
        lectures
    }
}
