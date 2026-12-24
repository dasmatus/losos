//! A new box and a new local edge against a real registrar. Everything they
//! ask passes through a front that notes the address, so the test sees that
//! the work went over GraphQL and that no old route was called.

use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{header, StatusCode, Uri};
use axum::Router;
use losos_registrar::{announce, join};

use crate::boxes::{announce_opts, join_opts, spoke_of};
use crate::common::{
    Edge, KubeStub, MeshFixture, TempDir, TenantSpec, GOOD_TOKEN, MESH_AGENT_TOKEN,
};

/// Passes every POST on to the registrar and keeps its path.
#[derive(Clone)]
struct Front {
    base: String,
    behind: String,
    client: reqwest::Client,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Front {
    async fn before(edge: &Edge) -> Front {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let front = Front {
            base: format!("http://{}", listener.local_addr().unwrap()),
            behind: edge.base.clone(),
            client: edge.client.clone(),
            asked: Arc::default(),
        };
        let routes = Router::new()
            .fallback(Front::pass)
            .with_state(front.clone());
        tokio::spawn(async move { axum::serve(listener, routes).await });
        front
    }

    async fn pass(State(front): State<Front>, uri: Uri, body: Bytes) -> (StatusCode, String) {
        front.asked.lock().unwrap().push(uri.path().to_string());
        let request = front
            .client
            .post(format!("{}{uri}", front.behind))
            .header(header::CONTENT_TYPE, "application/json")
            .body(body);
        let answer = request.send().await.unwrap();
        (answer.status(), answer.text().await.unwrap())
    }

    fn only_graphql(&self) {
        let asked = self.asked.lock().unwrap();
        assert!(!asked.is_empty());
        assert!(asked.iter().all(|path| path == "/graphql"), "{asked:?}");
    }
}

#[tokio::test]
async fn a_box_registers_and_beats_on_a_real_edge() {
    let boxes = [TenantSpec::new("mattbox", "mattbox.example", GOOD_TOKEN)];
    let edge = Edge::start("real-announce", &boxes).await;
    let front = Front::before(&edge).await;
    let dir = TempDir::new("real");
    let task = tokio::spawn(announce::run(announce_opts(&dir, &front.base)));
    let beats = || front.asked.lock().unwrap().len() >= 4;
    assert!(edge.wait_for(beats).await);
    task.abort();
    let known = edge.registry_json().unwrap_or_default();
    assert!(known.contains("mattbox.example"), "{known}");
    front.only_graphql();
    edge.shutdown().await;
}

#[tokio::test]
async fn a_box_joins_the_mesh_of_a_real_edge() {
    let kube = KubeStub::start(200).await;
    let boxes = [TenantSpec::new("mattbox", "mattbox.example", GOOD_TOKEN).with_cluster()];
    let mesh = MeshFixture::enabled(&kube.base);
    let edge = Edge::start_with_mesh("real-join", &boxes, mesh).await;
    let front = Front::before(&edge).await;
    let dir = TempDir::new("real");
    join::run(join_opts(&dir, &front.base)).await.unwrap();
    let kept = std::fs::read_to_string(dir.join("swarm-token")).unwrap();
    assert_eq!(kept.trim(), MESH_AGENT_TOKEN);
    front.only_graphql();
    edge.shutdown().await;
}

#[tokio::test]
async fn a_local_edge_relays_its_box_through_a_real_edge() {
    let spokes = [TenantSpec::new("acme", "acme.example", GOOD_TOKEN).with_relay_zone("example")];
    let hub = Edge::start("real-hub", &spokes).await;
    let front = Front::before(&hub).await;
    let spoke = spoke_of(&front.base).await;
    let relayed = || {
        let known = hub.registry_json().unwrap_or_default();
        known.contains("mattbox.example")
    };
    assert!(hub.wait_for(relayed).await, "{:?}", front.asked);
    let file = spoke.dir.join("uplink-tunnel.json");
    let tunnel = || std::fs::read_to_string(&file).unwrap_or_default();
    assert!(spoke.wait_for(|| tunnel().contains("acme.mattbox")).await);
    let asked = front.asked.lock().unwrap().clone();
    assert!(!asked.iter().any(|path| path == "/relay"), "{asked:?}");
    spoke.shutdown().await;
    hub.shutdown().await;
}
