//! What the endpoint takes: one POST of JSON, of a bounded size, in a
//! bounded time, for a bounded number of fields.

use std::time::{Duration, Instant};

use losos_edge_graph::EdgeGraph;
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

use crate::common::chain::start_chain;
use crate::common::escrow::set_payout;
use crate::common::{Edge, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use crate::twin::send;

pub(crate) fn boxes() -> Vec<TenantSpec> {
    vec![
        TenantSpec::new("seller-box", "seller.example", GOOD_TOKEN).with_market(),
        TenantSpec::new("buyer-box", "buyer.example", OTHER_TOKEN).with_market(),
    ]
}

pub(crate) fn signed(query: &str) -> Value {
    let who = json!({ "appliance_id": "seller-box", "token": GOOD_TOKEN });
    json!({ "query": query, "extensions": who })
}

#[tokio::test]
async fn only_a_post_of_json_is_taken() {
    let edge = Edge::start("graph-methods", &boxes()).await;
    let url = format!("{}{}", edge.base(), EdgeGraph::path());
    let body = signed("mutation { deregister }").to_string();
    let get = edge
        .client()
        .get(&url)
        .query(&[("query", "{ marketListings { id } }")]);
    let answer = get.send().await.expect("an answer");
    assert_eq!(answer.status().as_u16(), 405);
    let put = edge.client().put(&url).body(body.clone());
    let answer = put.send().await.expect("an answer");
    assert_eq!(answer.status().as_u16(), 405);

    let kinds = [
        ("application/x-www-form-urlencoded", 415),
        ("text/plain", 415),
        ("multipart/form-data; boundary=x", 415),
        ("application/graphql", 415),
        ("application/json; charset=utf-8", 200),
    ];
    for (kind, expected) in kinds {
        let post = edge.client().post(&url).header("content-type", kind);
        let answer = post.body(body.clone()).send().await.expect("an answer");
        assert_eq!(answer.status().as_u16(), expected, "{kind}");
        if expected == 200 {
            let headers = answer.headers();
            assert_eq!(headers["content-type"], "application/json");
            assert_eq!(headers["cache-control"], "no-store");
        }
    }
    let bare = edge.client().post(&url).body(body);
    let answer = bare.send().await.expect("an answer");
    assert_eq!(answer.status().as_u16(), 415);

    let who = json!({ "extensions": signed("")["extensions"] });
    let (status, said) = send(&edge, &who.to_string()).await;
    assert_eq!(status, 400, "{said}");
    edge.shutdown().await;
}

#[tokio::test]
async fn a_body_over_the_cap_is_never_read_whole() {
    let edge = Edge::start("graph-oversized", &boxes()).await;
    let mut body = signed("mutation { deregister }");
    body["padding"] = json!("x".repeat(600 * 1024));
    let (status, said) = send(&edge, &body.to_string()).await;
    assert_eq!(status, 413, "{said}");
    // Under it, a field still has its route's own cap of 16 KiB.
    let mut query =
        signed("mutation($input: RegisterInput!) { register(input: $input) { tunnel_port } }");
    query["variables"] = json!({ "input": { "hostname": "x".repeat(20 * 1024) } });
    let (status, said) = send(&edge, &query.to_string()).await;
    assert_eq!(status, 200, "{said}");
    let said: Value = serde_json::from_str(&said).expect("JSON");
    assert_eq!(said["errors"][0]["extensions"]["status"], 413, "{said}");
    edge.shutdown().await;
}

#[tokio::test]
async fn a_mutation_runs_once_and_the_ninth_field_not_at_all() {
    let (_chain, url) = start_chain().await;
    let edge = Edge::start_with_market("graph-once", &boxes(), &url).await;
    set_payout(&edge, 1).await;
    let listed = r#"marketListingCreate(input: { kind: "compute", unit_price: 500, capacity: 1 }) { listing_id }"#;
    let count = async || {
        let auth = json!({ "appliance_id": "seller-box", "token": GOOD_TOKEN });
        let (status, body) = edge.post("/market/account", auth).await;
        assert_eq!(status, 200, "{body}");
        let account: Value = serde_json::from_str(&body).expect("JSON");
        account["listings"].as_array().expect("listings").len()
    };
    let one = signed(&format!("mutation {{ {listed} }}")).to_string();
    let (status, said) = send(&edge, &one).await;
    assert_eq!(status, 200, "{said}");
    assert_eq!(count().await, 1, "{said}");

    let ten: Vec<String> = (0..10).map(|at| format!("a{at}: {listed}")).collect();
    let ten = signed(&format!("mutation {{ {} }}", ten.join(" "))).to_string();
    let (status, said) = send(&edge, &ten).await;
    assert_eq!(status, 200, "{said}");
    let said: Value = serde_json::from_str(&said).expect("JSON");
    assert_eq!(said["errors"][0]["extensions"]["status"], 429, "{said}");
    assert_eq!(count().await, 9);
    edge.shutdown().await;
}

/// Opens a request that says it is longer than what it sends.
pub(crate) async fn stalled(address: &str) -> TcpStream {
    let mut stream = TcpStream::connect(address).await.expect("connect");
    let head = format!(
        "POST {} HTTP/1.1\r\nhost: edge\r\ncontent-type: application/json\r\ncontent-length: 99\r\n\r\n{{",
        EdgeGraph::path()
    );
    stream.write_all(head.as_bytes()).await.expect("send");
    stream
}

#[tokio::test]
async fn slow_bodies_end_and_too_many_at_once_are_shed() {
    let edge = Edge::start("graph-slow", &boxes()).await;
    let address = edge.base().trim_start_matches("http://").to_string();
    let asked = Instant::now();
    let mut slow = Vec::new();
    for _ in 0..64 {
        slow.push(stalled(&address).await);
    }
    let query = signed("mutation { deregister }").to_string();
    let mut last = send(&edge, &query).await;
    while last.0 == 200 && asked.elapsed() < Duration::from_secs(4) {
        tokio::time::sleep(Duration::from_millis(20)).await;
        last = send(&edge, &query).await;
    }
    assert_eq!(last, (503, "busy; retry later".to_string()));
    // The routes have turns of their own.
    let auth = json!({ "appliance_id": "seller-box", "token": GOOD_TOKEN });
    assert_eq!(edge.post("/deregister", auth).await.0, 204);

    let mut answer = [0u8; 64];
    let read = tokio::time::timeout(Duration::from_secs(10), slow[0].read(&mut answer)).await;
    let read = read.expect("the edge gives up on it").expect("an answer");
    let answer = String::from_utf8_lossy(&answer[..read]);
    assert!(answer.starts_with("HTTP/1.1 504"), "{answer}");
    assert_eq!(send(&edge, &query).await.0, 200);
    edge.shutdown().await;
}
