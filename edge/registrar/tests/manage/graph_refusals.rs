//! What the endpoint refuses, and in which order: the key comes first, so
//! nobody without it has a query read.

use serde_json::json;

use super::{common::Edge, get, Gateway};

#[tokio::test]
async fn the_key_is_checked_before_the_query_is_read() {
    let gateway = Gateway::start().await;
    let route = get(&gateway.edge, "/manage/api/boxes", None).await;
    assert_eq!(route.0, 401);
    let wrong = "0".repeat(64);
    let query = json!({ "query": "{ boxes { boxes { id } } }" }).to_string();
    for key in [None, Some(wrong.as_str())] {
        for body in [query.clone(), "not a request".into(), " ".repeat(70_000)] {
            for kind in ["application/json", "text/plain"] {
                assert_eq!(gateway.post(key, kind, body.clone()).await, route);
            }
        }
    }
    gateway.edge.shutdown().await;
}

#[tokio::test]
async fn only_a_small_json_post_is_taken() {
    let gateway = Gateway::start().await;
    let key = Some(gateway.key.as_str());
    let query = json!({ "query": "{ boxes { boxes { id } } }" }).to_string();
    for (kind, body, status) in [
        ("application/json; charset=utf-8", query.clone(), 200),
        ("text/plain", query, 415),
        ("application/json", " ".repeat(65 * 1024), 413),
        ("application/json", "{}".into(), 400),
        (
            "application/json",
            json!({ "query": "{ gone }" }).to_string(),
            400,
        ),
    ] {
        let said = gateway.post(key, kind, body).await;
        assert_eq!(said.0, status, "{kind}: {}", said.1);
    }
    let path = "/manage/api/graphql?query=%7Bboxes%7Bboxes%7Bid%7D%7D%7D";
    assert_eq!(get(&gateway.edge, path, key).await.0, 405);

    let url = format!("{}/manage/api/graphql", gateway.edge.base);
    let request = gateway.edge.client.post(url).bearer_auth(&gateway.key);
    let asked = json!({ "query": "{ boxes { boxes { id } } }" });
    let said = request.json(&asked).send().await.unwrap();
    assert_eq!(said.headers()["cache-control"], "no-store");
    gateway.edge.shutdown().await;
}

#[tokio::test]
async fn an_edge_without_a_key_has_no_graph() {
    let edge = Edge::start("manage-graph-off", &[]).await;
    let route = get(&edge, "/manage/api/boxes", None).await;
    let gateway = Gateway {
        edge,
        key: String::new(),
    };
    let said = gateway.post(None, "application/json", "{}".into()).await;
    assert_eq!((said.0, &said), (404, &route));
    gateway.edge.shutdown().await;
}
