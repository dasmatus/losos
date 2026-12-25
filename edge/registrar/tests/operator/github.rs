//! The sign-in service, faked.

use super::MATUS_ID;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse as _;
use axum::routing::get;
use axum::{Json, Router};

pub(super) async fn fake_github() -> String {
    let app = Router::new().route(
        "/user",
        get(|headers: HeaderMap| async move {
            let auth = headers
                .get("authorization")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            match auth.strip_prefix("Bearer ") {
                Some("gho_matus") => {
                    Json(serde_json::json!({"id": MATUS_ID, "login": "dasmatus"})).into_response()
                }
                Some("gho_stranger") => {
                    Json(serde_json::json!({"id": 42, "login": "stranger"})).into_response()
                }
                _ => StatusCode::UNAUTHORIZED.into_response(),
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    url
}
