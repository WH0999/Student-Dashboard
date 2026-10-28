use backend::profile::Profile;

#[test]
fn rapla_course_id_normalizes_campus_and_course() {
    for (campus, prefix) in [
        (" Stuttgart ", "STG"),
        ("MANNHEIM", "MA"),
        ("Lörrach", "LÖR"),
        ("loerrach", "LÖR"),
        ("Bad Mergentheim", "MGH"),
        ("Center for Advanced Studies", "CAS"),
    ] {
        let profile = Profile::new(1, "Julian", campus, " tinf26 ", "8000244");
        assert_eq!(profile.rapla_course_id(), Some(format!("{prefix}-TINF26")));
        assert_eq!(profile.home_station_id(), "8000244");
    }
}

#[test]
fn unsupported_campus_has_no_rapla_course_id() {
    let profile = Profile::new(1, "Julian", "Unknown", "TINF26", "8000244");
    assert!(profile.rapla_course_id().is_none());
}
