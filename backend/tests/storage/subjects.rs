use backend::{
    lectures::lecture::Lecture,
    profile::profile::Profile,
    subjects::{link::SubjectLink, note::Note, subject::Subject},
};
use serde_json::{json, to_value};

#[tokio::test]
async fn links_crud_is_scoped_to_profile() {
    let db = crate::common::database().await;
    let a = Profile::create(&db, "A", "Mannheim", "TINF26", "1")
        .await
        .unwrap();
    let b = Profile::create(&db, "B", "Mannheim", "TINF26", "1")
        .await
        .unwrap();
    let aid = to_value(a).unwrap()["id"].as_i64().unwrap();
    let bid = to_value(b).unwrap()["id"].as_i64().unwrap();
    let subject = Subject::create(&db, "MA-TINF26", "Rust").await.unwrap();
    let link = SubjectLink::create(&db, aid, subject.id(), "O'Reilly", "https://example.org")
        .await
        .unwrap();
    assert!(
        SubjectLink::load(&db, bid, link.id())
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        SubjectLink::update(&db, bid, link.id(), "Other", "https://other.org")
            .await
            .unwrap()
            .is_none()
    );
    assert!(!SubjectLink::delete(&db, bid, link.id()).await.unwrap());
    let updated = SubjectLink::update(&db, aid, link.id(), "Updated", "https://new.org")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(to_value(updated).unwrap()["title"], "Updated");
    assert_eq!(
        SubjectLink::all_for_subject(&db, aid, subject.id())
            .await
            .unwrap()
            .len(),
        1
    );
    assert!(SubjectLink::delete(&db, aid, link.id()).await.unwrap());
    assert!(
        SubjectLink::load(&db, aid, link.id())
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn notes_upsert_preserves_id_and_isolates_profiles() {
    let db = crate::common::database().await;
    let mut ids = Vec::new();
    for name in ["A", "B"] {
        ids.push(
            to_value(
                Profile::create(&db, name, "Mannheim", "TINF26", "1")
                    .await
                    .unwrap(),
            )
            .unwrap()["id"]
                .as_i64()
                .unwrap(),
        );
    }
    let subject = Subject::create(&db, "MA-TINF26", "Rust").await.unwrap();
    let first = to_value(
        Note::save(&db, ids[0], subject.id(), "# First")
            .await
            .unwrap(),
    )
    .unwrap();
    Note::save(&db, ids[1], subject.id(), "Other")
        .await
        .unwrap();
    let updated = to_value(
        Note::save(&db, ids[0], subject.id(), "O'Reilly 🦀")
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(first["id"], updated["id"]);
    assert_eq!(updated["contentMd"], "O'Reilly 🦀");
    assert!(Note::delete(&db, ids[0], subject.id()).await.unwrap());
    assert!(!Note::delete(&db, ids[0], subject.id()).await.unwrap());
    assert_eq!(
        to_value(
            Note::load(&db, ids[1], subject.id())
                .await
                .unwrap()
                .unwrap()
        )
        .unwrap()["contentMd"],
        "Other"
    );
}

#[tokio::test]
async fn subject_sync_deduplicates_and_preserves_existing_data() {
    let db = crate::common::database().await;
    let lectures: Vec<Lecture> = [" Rust ", "rust", "", "  ", "Algorithms"].into_iter().map(|name| serde_json::from_value(json!({"name":name,"startTime":"2026-10-28T09:00:00+01:00","endTime":"2026-10-28T10:00:00+01:00"})).unwrap()).collect();
    Subject::sync(&db, "MA-TINF26", &lectures).await.unwrap();
    Subject::sync(&db, "MA-TINF26", &lectures).await.unwrap();
    let subjects = Subject::all_for_course(&db, "MA-TINF26").await.unwrap();
    assert_eq!(subjects.len(), 2);
    assert_eq!(subjects[0].name(), "Algorithms");
    Subject::sync(&db, "MA-TINF26", &[]).await.unwrap();
    assert_eq!(
        Subject::all_for_course(&db, "MA-TINF26")
            .await
            .unwrap()
            .len(),
        2
    );
    assert!(
        Subject::all_for_course(&db, "OTHER")
            .await
            .unwrap()
            .is_empty()
    );
    assert!(Subject::create(&db, "MA-TINF26", "RUST").await.is_err());
    assert!(Subject::create(&db, "MA-TINF26", " ").await.is_err());
}

#[tokio::test]
async fn foreign_keys_reject_orphans_and_cascade_profile_deletion() {
    let db = crate::common::database().await;
    let id = to_value(
        Profile::create(&db, "A", "Mannheim", "TINF26", "1")
            .await
            .unwrap(),
    )
    .unwrap()["id"]
        .as_i64()
        .unwrap();
    let subject = Subject::create(&db, "MA-TINF26", "Rust").await.unwrap();
    assert!(
        SubjectLink::create(&db, 999, subject.id(), "Bad", "https://example.org")
            .await
            .is_err()
    );
    assert!(Note::save(&db, id, 999, "Bad").await.is_err());
    SubjectLink::create(&db, id, subject.id(), "Good", "https://example.org")
        .await
        .unwrap();
    Note::save(&db, id, subject.id(), "Good").await.unwrap();
    sqlx::query("DELETE FROM profiles WHERE id = ?")
        .bind(id)
        .execute(&db)
        .await
        .unwrap();
    assert!(
        SubjectLink::all_for_subject(&db, id, subject.id())
            .await
            .unwrap()
            .is_empty()
    );
    assert!(Note::load(&db, id, subject.id()).await.unwrap().is_none());
}
