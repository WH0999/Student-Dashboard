//! Borrowed, chronologically ordered views of lecture collections.

use chrono::{Datelike, NaiveDate};

use crate::lectures::lecture::Lecture;

/// An owned lecture collection that exposes sorted, borrowed views.
pub struct Schedule {
    lectures: Vec<Lecture>,
}

impl Schedule {
    /// Takes ownership of lectures without cloning or reordering them.
    pub fn new(lectures: Vec<Lecture>) -> Self {
        Self { lectures }
    }

    /// Borrows all lectures in their original order.
    pub fn lectures(&self) -> &[Lecture] {
        &self.lectures
    }

    /// Returns lectures starting on the given offset-local date, ordered by start time.
    pub fn for_day(&self, date: NaiveDate) -> Vec<&Lecture> {
        let mut lectures: Vec<&Lecture> = self
            .lectures
            .iter()
            .filter(|lecture| lecture.start_time().date_naive() == date)
            .collect();

        lectures.sort_by_key(|lecture| lecture.start_time());
        lectures
    }

    /// Returns lectures in the given ISO week and week-year, ordered by start time.
    ///
    /// ISO weeks can cross calendar-year boundaries; the week-year must match as well.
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
