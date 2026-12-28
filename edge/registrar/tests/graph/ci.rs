//! Mesh CI's three small routes, both ways, on jobs the REST ones carried.

use serde_json::{json, Value};

use crate::common::echo::Echo;
use crate::common::{Edge, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use crate::twin::Twin;

async fn start(tag: &str) -> Edge {
    let tenants = [
        TenantSpec::new("alpha", "alpha.losos.cfd", GOOD_TOKEN).with_cluster(),
        TenantSpec::new("beta", "beta.losos.cfd", OTHER_TOKEN).with_cluster(),
    ];
    Edge::start_custom(tag, &tenants, |opts, dir| {
        opts.set_ci_dir(Some(dir.path_str("ci")));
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

/// `POST path`, without [`Edge::post`]'s second look at every answer: these
/// are megabytes.
async fn plain(edge: &Edge, path: &str, body: &Value) -> (u16, String) {
    let request = edge
        .client()
        .post(format!("{}{path}", edge.base()))
        .json(body);
    let answer = request.send().await.expect("an answer");
    let status = answer.status().as_u16();
    (status, answer.text().await.expect("a body"))
}

/// Beta writes the job's whole log, in reports the route takes, and ends it.
async fn finish(edge: &Edge, id: &str, log: &str) {
    // An ESC is six bytes in JSON and a newline two: 480 KiB a report.
    let pieces: Vec<&[u8]> = log.as_bytes().chunks(120 * 1024).collect();
    for (at, piece) in pieces.iter().enumerate() {
        let mut report = json!({
            "appliance_id": "beta", "token": OTHER_TOKEN, "id": id,
            "log": std::str::from_utf8(piece).expect("text"),
        });
        if at + 1 == pieces.len() {
            report["state"] = json!("success");
            report["exitCode"] = json!(0);
        }
        let (status, said) = plain(edge, "/ci/update", &report).await;
        assert_eq!(status, 200, "{said}");
    }
}

#[tokio::test]
async fn four_full_logs_fit_in_one_answer() {
    let edge = start("graph-ci-logs").await;
    // One MiB, the most the edge keeps of a log, and four times that as JSON.
    let log = "\u{1b}\n".repeat(512 * 1024);
    let mut ids = Vec::new();
    for _ in 0..4 {
        let id = job(&edge).await;
        assert!(!ids.contains(&id), "{id} twice");
        finish(&edge, &id, &log).await;
        ids.push(id);
    }
    let wanted: Vec<Value> = ids.iter().map(|id| json!({ "id": id })).collect();
    let wanted = json!({ "jobs": wanted });
    let mut asked = wanted.clone();
    asked["appliance_id"] = json!("alpha");
    asked["token"] = json!(GOOD_TOKEN);
    let (status, text) = plain(&edge, "/ci/jobs", &asked).await;
    let rest = Echo::expected(status, &text);
    let alpha = Twin::new(&edge, "alpha", GOOD_TOKEN);
    let graph = alpha.graph("/ci/jobs", &wanted).await;
    assert_eq!((rest.0, graph.0), (200, 200));
    // Not `assert_eq!`: it would print both answers.
    assert!(rest == graph, "the answers differ");
    for (at, id) in ids.iter().enumerate() {
        let seen = &graph.1["jobs"][at];
        assert_eq!(seen["id"], json!(id));
        assert_eq!(seen["state"], "success", "{id}");
        assert!(seen["log"] == log, "{id} lost some of its log");
    }
    edge.shutdown().await;
}
