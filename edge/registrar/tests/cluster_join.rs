//! `/cluster/join`: mesh enrolment, driven over a real socket.
//!
//! The route is on the public internet and hands out the credential that
//! makes a box a worker in the edge's Docker Swarm, so most cases are about
//! who is refused. A real Swarm join is `nix/tests/edge-swarm-join.nix`.

pub mod common;

use common::{Edge, MeshFixture, TenantSpec, GOOD_TOKEN, MESH_AGENT_TOKEN, OTHER_TOKEN};

/// An edge with a Swarm and nothing else: what `modules/edge.nix` starts.
fn swarm() -> MeshFixture {
    MeshFixture {
        kube_api: None,
        kube_token: None,
        ..MeshFixture::enabled("")
    }
}

/// A box gets the manager's address and the worker token, and gets them
/// again after a reinstall, from an edge that has no Kubernetes API.
#[tokio::test]
async fn a_cleared_tenant_joins_and_can_join_again() {
    let edge = Edge::start_with_mesh(
        "join-ok",
        &[TenantSpec::new("mattbox-01", "mattbox-01.losos.cfd", GOOD_TOKEN).with_cluster()],
        swarm(),
    )
    .await;

    for _ in 0..2 {
        let (status, body) = edge.join("mattbox-01", "mattbox-01", GOOD_TOKEN).await;
        assert_eq!(status, 200, "body: {body}");
        let parsed: serde_json::Value = serde_json::from_str(&body).expect("join returns JSON");
        assert_eq!(parsed["token"], MESH_AGENT_TOKEN);
        assert_eq!(parsed["server_addr"], "https://198.51.100.7:9345");
        assert_eq!(parsed["node_name"], "mattbox-01");
    }

    edge.shutdown().await;
}

/// Proxy membership does not imply mesh membership. A tenant without
/// `losos.edge.tenants.<id>.cluster` authenticates perfectly well and is still
/// refused — and gets no node token out of the exchange.
#[tokio::test]
async fn a_tenant_without_the_cluster_flag_is_refused() {
    let edge = Edge::start_with_mesh(
        "join-noflag",
        &[TenantSpec::new(
            "mattbox-01",
            "mattbox-01.losos.cfd",
            GOOD_TOKEN,
        )],
        swarm(),
    )
    .await;

    let (status, body) = edge.join("mattbox-01", "mattbox-01", GOOD_TOKEN).await;
    assert_eq!(status, 403, "body: {body}");
    assert!(
        !body.contains(MESH_AGENT_TOKEN),
        "a refused join leaked the node token: {body}"
    );

    edge.shutdown().await;
}

/// Without this gate any cleared tenant could publish a compute window for a
/// neighbour's node.
#[tokio::test]
async fn a_tenant_cannot_join_under_another_nodes_name() {
    let edge = Edge::start_with_mesh(
        "join-nodename",
        &[
            TenantSpec::new("mattbox-01", "mattbox-01.losos.cfd", GOOD_TOKEN).with_cluster(),
            TenantSpec::new("mattbox-02", "mattbox-02.losos.cfd", OTHER_TOKEN).with_cluster(),
        ],
        swarm(),
    )
    .await;

    let (status, body) = edge.join("mattbox-01", "mattbox-02", GOOD_TOKEN).await;
    assert_eq!(status, 403, "body: {body}");

    edge.shutdown().await;
}

/// Authentication is unchanged: the join route reuses the per-appliance token
/// and mints nothing new, so an unknown id and a wrong token are 401 here for
/// exactly the reasons they are on `/register`.
#[tokio::test]
async fn an_unauthenticated_join_is_refused() {
    let edge = Edge::start_with_mesh(
        "join-auth",
        &[TenantSpec::new("mattbox-01", "mattbox-01.losos.cfd", GOOD_TOKEN).with_cluster()],
        swarm(),
    )
    .await;

    for (id, token) in [
        ("mattbox-01", OTHER_TOKEN),
        ("mattbox-01", ""),
        ("intruder", GOOD_TOKEN),
    ] {
        let (status, body) = edge.join(id, id, token).await;
        assert_eq!(status, 401, "{id:?} got in; body: {body}");
    }

    edge.shutdown().await;
}

/// A browser is not a trust boundary, and neither is lososd. The window bounds
/// end up in a file the edge acts on, so a malformed one is a 400 rather than
/// something clamped into range.
#[tokio::test]
async fn a_malformed_window_is_rejected_not_clamped() {
    let edge = Edge::start_with_mesh(
        "join-window",
        &[TenantSpec::new("mattbox-01", "mattbox-01.losos.cfd", GOOD_TOKEN).with_cluster()],
        swarm(),
    )
    .await;

    for (start, end) in [
        ("24:00", "07:00"),
        ("23:00", "23:60"),
        ("7:00", "07:00"),
        ("23:00", "0700"),
        ("", "07:00"),
        ("23:00 ; kubectl delete node mattbox-02", "07:00"),
    ] {
        let (status, body) = edge
            .post(
                "/cluster/join",
                serde_json::json!({
                    "appliance_id": "mattbox-01",
                    "token": GOOD_TOKEN,
                    "node_name": "mattbox-01",
                    "share_compute": true,
                    "window_start": start,
                    "window_end": end,
                }),
            )
            .await;
        assert_eq!(status, 400, "{start:?}-{end:?} was accepted; body: {body}");
    }

    edge.shutdown().await;
}

/// An edge with `losos.edge.cluster.enable = false` runs `serve` without the
/// mesh flags. The route still exists — one binary, one argument list — and
/// answers 503, while everything the master proxy does keeps working.
#[tokio::test]
async fn an_edge_without_a_mesh_answers_503_and_still_proxies() {
    let edge = Edge::start(
        "join-nomesh",
        &[TenantSpec::new("mattbox-01", "mattbox-01.losos.cfd", GOOD_TOKEN).with_cluster()],
    )
    .await;

    let (status, body) = edge.join("mattbox-01", "mattbox-01", GOOD_TOKEN).await;
    assert_eq!(status, 503, "body: {body}");

    // The proxy half is untouched.
    let (status, body) = edge
        .register("mattbox-01", "mattbox-01.losos.cfd", GOOD_TOKEN)
        .await;
    assert_eq!(status, 200, "body: {body}");

    edge.shutdown().await;
}

/// The window an appliance sent has to reach the file the edge's mesh
/// reads, or the whole opt-in is decoration.
#[tokio::test]
async fn an_accepted_join_publishes_the_compute_window() {
    let edge = Edge::start_with_mesh(
        "join-windowfile",
        &[TenantSpec::new("mattbox-01", "mattbox-01.losos.cfd", GOOD_TOKEN).with_cluster()],
        swarm(),
    )
    .await;

    assert_eq!(
        edge.join("mattbox-01", "mattbox-01", GOOD_TOKEN).await.0,
        200
    );
    assert!(
        edge.wait_for(|| edge
            .compute_windows()
            .is_some_and(|w| !w["nodes"].as_array().expect("nodes is a list").is_empty()))
            .await,
        "the window never reached compute-windows.json: {:?}",
        edge.compute_windows()
    );

    let published = edge.compute_windows().expect("compute-windows.json exists");
    let node = &published["nodes"][0];
    assert_eq!(node["node_name"], "mattbox-01");
    assert_eq!(node["share_compute"], true);
    assert_eq!(node["window_start"], "23:00");
    assert_eq!(node["window_end"], "07:00");

    edge.shutdown().await;
}

/// A window outlives the heartbeat TTL by design — nothing about it expires —
/// so the operator whitelist has to be what ages it out, as it is for
/// hostnames and tunnels. Otherwise a de-whitelisted tenant keeps steering the
/// window of its node and the map only ever grows.
#[tokio::test]
async fn a_de_whitelisted_tenant_loses_its_published_window() {
    let edge = Edge::start_with_mesh(
        "join-dropwindow",
        &[
            TenantSpec::new("alpha", "alpha.losos.cfd", GOOD_TOKEN).with_cluster(),
            TenantSpec::new("beta", "beta.losos.cfd", OTHER_TOKEN).with_cluster(),
        ],
        swarm(),
    )
    .await;

    assert_eq!(edge.join("alpha", "alpha", GOOD_TOKEN).await.0, 200);
    assert_eq!(edge.join("beta", "beta", OTHER_TOKEN).await.0, 200);
    assert!(
        edge.wait_for(|| edge
            .compute_windows()
            .is_some_and(|w| w["nodes"].as_array().is_some_and(|n| n.len() == 2)))
            .await,
        "both windows never landed: {:?}",
        edge.compute_windows()
    );

    edge.rewrite_tenants(&[TenantSpec::new("alpha", "alpha.losos.cfd", GOOD_TOKEN).with_cluster()]);

    assert!(
        edge.wait_for(|| edge
            .compute_windows()
            .is_some_and(|w| w["nodes"].as_array().is_some_and(|n| n.len() == 1)))
            .await,
        "beta kept its window after leaving the whitelist: {:?}",
        edge.compute_windows()
    );
    let published = edge.compute_windows().expect("compute-windows.json exists");
    assert_eq!(published["nodes"][0]["node_name"], "alpha");

    // And the drop is durable, not just in memory: the next boot re-reads this.
    assert!(
        edge.registry_json()
            .is_some_and(|r| !r.contains("\"beta\"")),
        "the registry kept beta's window: {:?}",
        edge.registry_json()
    );

    edge.shutdown().await;
}
