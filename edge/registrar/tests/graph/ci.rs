//! Mesh CI's three small routes, both ways, on jobs the REST ones carried.

use serde_json::{json, Value};

use crate::common::{Edge, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use crate::twin::Twin;

async fn start(tag: &str) -> Edge {
    let tenants = [
        TenantSpec::new("alpha", "alpha.losos.cfd", GOOD_TOKEN).with_cluster(),
        TenantSpec::new("beta", "beta.losos.cfd", OTHER_TOKEN).with_cluster(),
    ];
    Edge::start_custom(tag, &tenants, |opts, dir| {
        opts.ci_dir = Some(dir.path_str("ci"));
    })
    .await
}

/// Alpha sends a job and beta takes it: its id.
async fn job(edge: &Edge) -> String {
    let submit = json!({
        "appliance_id": "alpha", "token": GOOD_TOKEN, "archive": "",
        "job": { "name": "CI / build", "payload": {}, "timeoutSecs": 60 },
    });
    let (status, body) = edge.post("/ci/submit", submit).await;
    assert_eq!(status, 200, "{body}");
    let claim = json!({ "appliance_id": "beta", "token": OTHER_TOKEN, "foreign": true });
    let (status, body) = edge.post("/ci/claim", claim).await;
    assert_eq!(status, 200, "{body}");
    let claimed: Value = serde_json::from_str(&body).expect("JSON");
    claimed["id"].as_str().expect("an id").to_string()
}

#[tokio::test]
async fn a_job_is_reported_read_and_cancelled() {
    let edge = start("graph-ci").await;
    let (alpha, beta) = (
        Twin::new(&edge, "alpha", GOOD_TOKEN),
        Twin::new(&edge, "beta", OTHER_TOKEN),
    );
    let id = job(&edge).await;
    let log = json!({ "id": id, "log": "compiling \"é\"\n" });
    let told = beta.same("/ci/update", log).await;
    assert_eq!(told, (200, json!({ "cancel": false })));

    let wanted = json!({ "jobs": [{ "id": id, "logFrom": 5 }, { "id": "gone" }] });
    let (_, seen) = alpha.same("/ci/jobs", wanted.clone()).await;
    assert_eq!(seen["jobs"][0]["runner"], "beta", "{seen}");
    assert!(seen["jobs"][0].get("exitCode").is_none(), "{seen}");
    assert_eq!(seen["jobs"][1]["state"], "lost", "{seen}");

    assert_eq!(alpha.same("/ci/cancel", json!({ "id": id })).await.0, 204);
    let told = beta.same("/ci/update", json!({ "id": id })).await;
    assert_eq!(told, (200, json!({ "cancel": true })));

    // A report as large as the route takes, once over GraphQL.
    let report = json!({
        "id": id, "log": "x".repeat(500 * 1024), "state": "failure",
        "exitCode": -1, "outputs": { "tag": "v1" },
    });
    let (status, said) = beta.graph("/ci/update", &report).await;
    assert_eq!(status, 200, "{said}");
    let (_, seen) = alpha.same("/ci/jobs", wanted).await;
    let ended = &seen["jobs"][0];
    assert_eq!(ended["exitCode"], -1);
    assert!(ended["logLen"].as_u64().is_some_and(|size| size > 500_000));
    edge.shutdown().await;
}

#[tokio::test]
async fn a_job_of_another_box_is_not_there() {
    let edge = start("graph-ci-others").await;
    let id = job(&edge).await;
    let beta = Twin::new(&edge, "beta", OTHER_TOKEN);
    assert_eq!(beta.same("/ci/cancel", json!({ "id": id })).await.0, 404);
    let alpha = Twin::new(&edge, "alpha", GOOD_TOKEN);
    // Whoever does not run the job is told to stop.
    let told = alpha.same("/ci/update", json!({ "id": id })).await;
    assert_eq!(told, (200, json!({ "cancel": true })));
    edge.shutdown().await;
}
