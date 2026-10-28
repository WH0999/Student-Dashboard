use backend::lectures::{lecture::Lecture, schedule::Schedule};
use chrono::NaiveDate;
use serde_json::json;
fn lecture(name: &str, start: &str) -> Lecture {
    serde_json::from_value(json!({"name":name,"startTime":start,"endTime":start})).unwrap()
}
#[test]
fn day_filters_and_sorts_lectures() {
    let schedule = Schedule::new(vec![
        lecture("Late", "2026-10-28T15:00:00+01:00"),
        lecture("Other", "2026-10-29T09:00:00+01:00"),
        lecture("Early", "2026-10-28T08:00:00+01:00"),
    ]);
    let names: Vec<_> = schedule
        .for_day(NaiveDate::from_ymd_opt(2026, 10, 28).unwrap())
        .into_iter()
        .map(|l| l.name())
        .collect();
    assert_eq!(names, ["Early", "Late"]);
    assert!(
        schedule
            .for_day(NaiveDate::from_ymd_opt(2026, 11, 1).unwrap())
            .is_empty()
    );
}
#[test]
fn iso_week_handles_year_boundary_and_excludes_same_week_in_other_years() {
    let schedule = Schedule::new(vec![
        lecture("Friday", "2021-01-01T09:00:00+01:00"),
        lecture("Monday", "2020-12-28T09:00:00+01:00"),
        lecture("Next", "2021-01-04T09:00:00+01:00"),
        lecture("Other year", "2022-01-01T09:00:00+01:00"),
    ]);
    let names: Vec<_> = schedule
        .for_week(NaiveDate::from_ymd_opt(2021, 1, 1).unwrap())
        .into_iter()
        .map(|l| l.name())
        .collect();
    assert_eq!(names, ["Monday", "Friday"]);
}
#[test]
fn lecture_defaults_and_json_contract() {
    let l = lecture("Rust", "2026-10-28T09:00:00+01:00");
    assert!(l.rooms().is_empty());
    assert!(l.lecturer().is_none());
    assert!(l.lecture_type().is_none());
    assert!(l.course().is_none());
    assert!(serde_json::to_value(l).unwrap().get("startTime").is_some());
}

#[test]
fn optional_metadata_is_borrowed_without_changing_json_values() {
    let lecture: Lecture = serde_json::from_value(json!({
        "name": "Rust",
        "startTime": "2026-10-28T09:00:00+01:00",
        "endTime": "2026-10-28T10:00:00+01:00",
        "lecturer": "Ada",
        "type": "Seminar",
        "course": "MA-TINF26"
    }))
    .unwrap();
    assert_eq!(lecture.lecturer(), Some("Ada"));
    assert_eq!(lecture.lecture_type(), Some("Seminar"));
    assert_eq!(lecture.course(), Some("MA-TINF26"));
    let serialized = serde_json::to_value(lecture).unwrap();
    assert_eq!(serialized["type"], "Seminar");
    assert_eq!(serialized["course"], "MA-TINF26");
}
