use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use backend::{http::http_server::HttpServer, storage::state::AppState};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

async fn app() -> Router {
    HttpServer::router(Arc::new(AppState::from_database(
        crate::common::database().await,
    )))
}

fn profile() -> Value {
    json!({"name": " Julian ", "dhbw": " Mannheim ", "course": " TINF26 ", "home_station_id": " 8000244 "})
}

async fn request(
    app: &Router,
    method: &str,
    path: &str,
    body: &str,
    content_type: Option<&str>,
) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(path);
    if let Some(value) = content_type {
        request = request.header("content-type", value);
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::from(body.to_owned())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    assert_eq!(response.headers()["content-type"], "application/json");
    let body = to_bytes(response.into_body(), 4 * 1024 * 1024)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&body).expect("valid JSON response"),
    )
}

async fn json_request(app: &Router, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
    request(
        app,
        method,
        path,
        &body.to_string(),
        Some("application/json"),
    )
    .await
}

fn assert_error(status: StatusCode, body: &Value, expected: StatusCode, code: &str) {
    assert_eq!(status, expected, "{body}");
    assert_eq!(body["error"]["code"], code);
    assert!(!body["error"]["message"].as_str().unwrap().is_empty());
}

#[tokio::test]
async fn create_returns_generated_id_and_trimmed_fields_and_get_returns_saved_profile() {
    let app = app().await;
    let (status, created) = json_request(&app, "POST", "/profiles", profile()).await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(created["id"].as_i64().unwrap() > 0);
    assert_eq!(created["name"], "Julian");
    assert_eq!(created["dhbw"], "Mannheim");
    assert_eq!(created["course"], "TINF26");
    assert_eq!(created["home_station_id"], "8000244");
    let (status, loaded) = request(
        &app,
        "GET",
        &format!("/profiles/{}", created["id"]),
        "",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(loaded, created);
}

#[tokio::test]
async fn update_replaces_all_fields_without_changing_other_profiles() {
    let app = app().await;
    let (_, first) = json_request(&app, "POST", "/profiles", profile()).await;
    let (_, second) = json_request(&app, "POST", "/profiles", profile()).await;
    assert_ne!(first["id"], second["id"]);
    let path = format!("/profiles/{}", first["id"]);
    let replacement = json!({"name":" Kristian ","dhbw":" Stuttgart ","course":" TINF27 ","home_station_id":" 8000096 "});
    let (status, updated) = json_request(&app, "PUT", &path, replacement).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        updated,
        json!({"id":first["id"],"name":"Kristian","dhbw":"Stuttgart","course":"TINF27","home_station_id":"8000096"})
    );
    let (_, loaded) = request(&app, "GET", &path, "", None).await;
    assert_eq!(loaded, updated);
    let (_, unchanged) = request(
        &app,
        "GET",
        &format!("/profiles/{}", second["id"]),
        "",
        None,
    )
    .await;
    assert_eq!(unchanged, second);
}

#[tokio::test]
async fn missing_profiles_return_404_and_put_does_not_create_them() {
    let app = app().await;
    for method in ["GET", "PUT", "GET"] {
        let (status, body) = json_request(&app, method, "/profiles/99", profile()).await;
        assert_error(status, &body, StatusCode::NOT_FOUND, "profile_not_found");
    }
}

#[tokio::test]
async fn invalid_ids_return_json_errors_for_get_and_put() {
    let app = app().await;
    for id in ["0", "-1", "abc", "9223372036854775808"] {
        for method in ["GET", "PUT"] {
            let (status, body) =
                json_request(&app, method, &format!("/profiles/{id}"), profile()).await;
            assert_error(status, &body, StatusCode::BAD_REQUEST, "invalid_profile_id");
        }
    }
}

#[tokio::test]
async fn blank_fields_are_rejected_for_create_and_update_without_modifying_storage() {
    let app = app().await;
    let (_, original) = json_request(&app, "POST", "/profiles", profile()).await;
    let path = format!("/profiles/{}", original["id"]);
    for field in ["name", "dhbw", "course", "home_station_id"] {
        for blank in ["", " \t\n "] {
            let mut invalid = profile();
            invalid[field] = json!(blank);
            for (method, path) in [("POST", "/profiles"), ("PUT", path.as_str())] {
                let (status, body) = json_request(&app, method, path, invalid.clone()).await;
                assert_error(
                    status,
                    &body,
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "validation_error",
                );
            }
        }
    }
    let (_, loaded) = request(&app, "GET", &path, "", None).await;
    assert_eq!(loaded, original);
    let (status, _) = request(&app, "GET", "/profiles/2", "", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn malformed_or_incompatible_json_is_rejected_for_create_and_update() {
    let app = app().await;
    let mut unknown = profile();
    unknown["extra"] = json!(true);
    let mut wrong_type = profile();
    wrong_type["name"] = json!(42);
    let mut missing = profile();
    missing.as_object_mut().unwrap().remove("course");
    for (method, path) in [("POST", "/profiles"), ("PUT", "/profiles/1")] {
        for body in [unknown.clone(), wrong_type.clone(), missing.clone()] {
            let (status, body) = json_request(&app, method, path, body).await;
            assert_error(
                status,
                &body,
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_json",
            );
        }
        for (content_type, raw, expected) in [
            (Some("application/json"), "{", StatusCode::BAD_REQUEST),
            (None, "{}", StatusCode::UNSUPPORTED_MEDIA_TYPE),
            (Some("text/plain"), "{}", StatusCode::UNSUPPORTED_MEDIA_TYPE),
        ] {
            let (status, body) = request(&app, method, path, raw, content_type).await;
            assert_error(status, &body, expected, "invalid_json");
        }
    }
}

#[tokio::test]
async fn database_failure_returns_generic_json_error_without_sql_details() {
    let pool = crate::common::database().await;
    let app = HttpServer::router(Arc::new(AppState::from_database(pool.clone())));
    pool.close().await;
    for method in ["GET", "PUT", "POST"] {
        let path = if method == "POST" {
            "/profiles"
        } else {
            "/profiles/1"
        };
        let (status, body) = json_request(&app, method, path, profile()).await;
        assert_error(
            status,
            &body,
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal_error",
        );
        assert_eq!(body["error"]["message"], "An internal error occurred");
    }
}
