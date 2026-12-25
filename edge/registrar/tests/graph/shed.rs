//! An edge too busy to hear its boxes does not take them for gone.

use std::time::{Duration, Instant};

use serde_json::Value;

use crate::common::{Edge, GOOD_TOKEN};
use crate::requests::{boxes, signed, stalled};
use crate::twin::send;

/// Whether the edge still has the box, as it keeps its registry on disk.
fn registered(edge: &Edge) -> bool {
    let text = edge.registry_json().expect("the registry");
    let registry: Value = serde_json::from_str(&text).expect("JSON");
    registry["tenants"].get("seller-box").is_some()
}

#[tokio::test]
async fn a_box_outlives_its_ttl_while_requests_are_turned_away() {
    let ttl = Duration::from_secs(2);
    let edge = Edge::start_custom("graph-shed", &boxes(), move |opts, _| {
        opts.set_heartbeat_ttl(ttl);
    })
    .await;
    let address = edge.base().trim_start_matches("http://").to_string();
    let mut slow = Vec::new();
    for _ in 0..64 {
        slow.push(stalled(&address).await);
    }
    let query = signed("{ __typename }").to_string();
    let turned_away = || async { send(&edge, &query).await.0 == 503 };
    assert!(edge.wait_for_async(turned_away).await, "no turn was held");

    let (status, body) = edge
        .register("seller-box", "seller.example", GOOD_TOKEN)
        .await;
    assert_eq!(status, 200, "{body}");
    // The stalled requests hold their turns for 5 s and the last refusal
    // counts for one TTL more, so this ends seconds before either could.
    let heard = Instant::now();
    while heard.elapsed() < ttl + Duration::from_millis(500) {
        turned_away().await;
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(registered(&edge), "a live box was pruned");

    // Without refusals the same silence ends its registration.
    drop(slow);
    let gone = edge.wait_for(|| !registered(&edge)).await;
    assert!(gone, "nothing prunes on this edge");
    edge.shutdown().await;
}
