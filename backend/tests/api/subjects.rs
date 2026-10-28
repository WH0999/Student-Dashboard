use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use backend::{
    http::http_server::HttpServer, profile::profile::Profile, storage::state::AppState,
    subjects::subject::Subject,
};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;
async fn fixture() -> (Router, i64, i64) {
    let db = crate::common::database().await;
    let p = Profile::create(&db, "A", "Mannheim", "TINF26", "1")
        .await
        .unwrap();
    let id = serde_json::to_value(p).unwrap()["id"].as_i64().unwrap();
    let s = Subject::create(&db, "MA-TINF26", "Rust").await.unwrap();
    (
        HttpServer::router(Arc::new(AppState::from_database(db))),
        id,
        s.id(),
    )
}
async fn request(app: &Router, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 2_000_000).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}
#[tokio::test]
async fn notes_roundtrip_and_delete() {
    let (app, p, s) = fixture().await;
    let path = format!("/profiles/{p}/subjects/{s}/notes");
    assert_eq!(
        request(&app, "GET", &path, Value::Null).await.0,
        StatusCode::NOT_FOUND
    );
    let (status, note) = request(&app, "PUT", &path, json!({"contentMd":"# Rust 🦀"})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(note["contentMd"], "# Rust 🦀");
    let (status, loaded) = request(&app, "GET", &path, Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(loaded, note);
    assert_eq!(
        request(&app, "DELETE", &path, Value::Null).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        request(&app, "GET", &path, Value::Null).await.0,
        StatusCode::NOT_FOUND
    );
}
#[tokio::test]
async fn notes_reject_oversize_and_wrong_course() {
    let (app, p, s) = fixture().await;
    let path = format!("/profiles/{p}/subjects/{s}/notes");
    assert_eq!(
        request(
            &app,
            "PUT",
            &path,
            json!({"contentMd":"x".repeat(1_000_001)})
        )
        .await
        .0,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    let (status, other) = request(
        &app,
        "POST",
        "/profiles",
        json!({"name":"B","dhbw":"Stuttgart","course":"OTHER","home_station_id":"1"}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let path = format!("/profiles/{}/subjects/{s}/notes", other["id"]);
    assert_eq!(
        request(&app, "PUT", &path, json!({"contentMd":"Bad"}))
            .await
            .0,
        StatusCode::NOT_FOUND
    );
}
#[tokio::test]
async fn links_create_validate_and_delete() {
    let (app, p, s) = fixture().await;
    let path = format!("/profiles/{p}/subjects/{s}/links");
    for body in [
        json!({"title":" ","url":"https://example.org"}),
        json!({"title":"Title","url":"javascript:alert(1)"}),
    ] {
        assert_eq!(
            request(&app, "POST", &path, body).await.0,
            StatusCode::BAD_REQUEST
        );
    }
    let (status, link) = request(
        &app,
        "POST",
        &path,
        json!({"title":" Rust ","url":" https://example.org "}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(link["title"], "Rust");
    let (status, list) = request(&app, "GET", &path, Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(
        request(
            &app,
            "DELETE",
            &format!("/profiles/{p}/links/{}", link["id"]),
            Value::Null
        )
        .await
        .0,
        StatusCode::NO_CONTENT
    );
}
#[tokio::test]
async fn link_put_updates_existing_link_without_creating_another() {
    let (app, p, s) = fixture().await;
    let path = format!("/profiles/{p}/subjects/{s}/links");
    let (_, link) = request(
        &app,
        "POST",
        &path,
        json!({"title":"Before","url":"https://example.org"}),
    )
    .await;
    let (status, updated) = request(
        &app,
        "PUT",
        &format!("/profiles/{p}/links/{}", link["id"]),
        json!({"title":"After","url":"https://new.org"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["id"], link["id"]);
    assert_eq!(updated["title"], "After");
    assert_eq!(
        request(&app, "GET", &path, Value::Null)
            .await
            .1
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
#[tokio::test]
async fn subjects_route_validates_missing_profile() {
    let (app, _, _) = fixture().await;
    // An absent profile should be handled by get_subjects before any Rapla request.
    let (status, _) = request(&app, "GET", "/profiles/999999/subjects", Value::Null).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // A malformed ID distinguishes a registered handler from the router's 404 fallback.
    assert_eq!(
        request(&app, "GET", "/profiles/not-an-id/subjects", Value::Null)
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
}
#[tokio::test]
async fn schedule_rejects_invalid_dates_and_missing_profiles_without_network() {
    let (app, _, _) = fixture().await;
    for period in ["day", "week"] {
        assert_eq!(
            request(
                &app,
                "GET",
                &format!("/profiles/999999/schedule/{period}?date=invalid"),
                Value::Null
            )
            .await
            .0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            request(
                &app,
                "GET",
                &format!("/profiles/999999/schedule/{period}?date=2026-10-28"),
                Value::Null
            )
            .await
            .0,
            StatusCode::NOT_FOUND
        );
    }
}
