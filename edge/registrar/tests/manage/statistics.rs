//! What the manage page counts.

use super::{get, key, start, start_with, METRICS, TOKEN};
use axum::Router;

#[tokio::test]
async fn statistics_are_what_traefik_counted_with_each_box_named() {
    let traefik = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/metrics", traefik.local_addr().unwrap());
    let app = Router::new().route("/metrics", axum::routing::get(|| async { METRICS }));
    tokio::spawn(async move { axum::serve(traefik, app).await.unwrap() });

    let edge = start_with(None, None, Some(url)).await;
    let key = key(&edge);
    assert_eq!(get(&edge, "/manage/api/statistics", None).await.0, 401);
    edge.register("office-box", "office-box.example.test", TOKEN)
        .await;

    // The first reading is taken as the registrar starts, and the box's
    // name joins once a reconcile pass has routed it.
    let mut doc = serde_json::Value::Null;
    for _ in 0..50 {
        let (status, body) = get(&edge, "/manage/api/statistics", Some(&key)).await;
        assert_eq!(status, 200, "{body}");
        doc = serde_json::from_str(&body).unwrap();
        if doc["available"] == true && doc["routes"][0]["host"].is_string() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(doc["available"], true, "{doc}");
    assert_eq!(doc["totals"]["requests"], 45.0);
    assert_eq!(doc["totals"]["clientErrors"], 3.0);
    assert_eq!(doc["totals"]["serverErrors"], 2.0);
    assert_eq!(doc["totals"]["openConnections"], 2.0);
    assert_eq!(doc["codes"]["2xx"], 40.0);
    assert_eq!(doc["since"], "2026-10-21T16:26:40Z");
    let routes = doc["routes"].as_array().unwrap();
    assert_eq!(routes.len(), 1, "{doc}");
    assert_eq!(routes[0]["name"], "office-box");
    assert_eq!(routes[0]["host"], "office-box.example.test");
    assert_eq!(routes[0]["serverErrors"], 2.0);
    edge.shutdown().await;
}

#[tokio::test]
async fn statistics_without_traefik_say_why() {
    let edge = start(None, None).await;
    let (status, body) = get(&edge, "/manage/api/statistics", Some(&key(&edge))).await;
    assert_eq!(status, 200);
    let doc: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(doc["available"], false);
    assert_eq!(doc["reason"], "this edge does not read Traefik's counters");
    edge.shutdown().await;
}
