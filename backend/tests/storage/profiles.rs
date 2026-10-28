use backend::profile::profile::Profile;

#[tokio::test]
async fn creates_distinct_ids_and_round_trips_special_characters() {
    let pool = crate::common::database().await;
    let name = "O'Brien 🎓'; DROP TABLE profiles; --";
    let first = Profile::create(&pool, name, "Mannheim", "TINF26", "8000244")
        .await
        .unwrap();
    let second = Profile::create(&pool, "Second", "Stuttgart", "TINF27", "8000096")
        .await
        .unwrap();
    let first = serde_json::to_value(first).unwrap();
    let second = serde_json::to_value(second).unwrap();
    assert_ne!(first["id"], second["id"]);
    let loaded = Profile::load(&pool, first["id"].as_i64().unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(serde_json::to_value(loaded).unwrap(), first);
    assert_eq!(first["name"], name);
}

#[tokio::test]
async fn missing_load_and_update_return_none_without_creating_a_row() {
    let pool = crate::common::database().await;
    assert!(Profile::load(&pool, 99).await.unwrap().is_none());
    assert!(
        Profile::update(&pool, 99, "Test", "Mannheim", "TINF26", "8000244")
            .await
            .unwrap()
            .is_none()
    );
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM profiles")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
}

#[tokio::test]
async fn update_persists_every_field_and_keeps_other_profiles_unchanged() {
    let pool = crate::common::database().await;
    let first = Profile::create(&pool, "First", "Mannheim", "TINF26", "8000244")
        .await
        .unwrap();
    let other = Profile::create(&pool, "Second", "Mannheim", "TINF26", "8000244")
        .await
        .unwrap();
    let first = serde_json::to_value(first).unwrap();
    let other = serde_json::to_value(other).unwrap();
    let id = first["id"].as_i64().unwrap();
    let updated = Profile::update(&pool, id, "Changed", "Stuttgart", "TINF27", "8000096")
        .await
        .unwrap()
        .unwrap();
    let expected = serde_json::json!({"id": id,"name":"Changed","dhbw":"Stuttgart","course":"TINF27","home_station_id":"8000096"});
    assert_eq!(serde_json::to_value(updated).unwrap(), expected);
    assert_eq!(
        serde_json::to_value(Profile::load(&pool, id).await.unwrap().unwrap()).unwrap(),
        expected
    );
    assert_eq!(
        serde_json::to_value(
            Profile::load(&pool, other["id"].as_i64().unwrap())
                .await
                .unwrap()
                .unwrap()
        )
        .unwrap(),
        other
    );
}
