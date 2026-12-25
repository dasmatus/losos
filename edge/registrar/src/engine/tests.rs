use serde_json::{json, Value};

use super::fake::Fake;
use super::{Engine, EngineError, Services, Socket};

#[tokio::test]
async fn a_node_is_found_by_its_label() {
    let engine = Fake::answering(&[(200, json!([{ "ID": "n1" }, { "ID": "n2" }]))]);
    let nodes = engine.nodes_labelled("losos.node", "box-1").await;
    assert_eq!(nodes.expect("nodes"), ["n1", "n2"]);
    let path = &engine.asked()[0].path;
    assert_eq!(
        path,
        "/nodes?filters=%7B%22label%22%3A%5B%22losos.node%3Dbox-1%22%5D%7D"
    );
}

#[tokio::test]
async fn a_refusal_carries_dockers_words() {
    let engine = Fake::answering(&[(409, json!({ "message": "name conflicts" }))]);
    let why = engine.create_service(json!({})).await.expect_err("taken");
    assert!(why.is_taken() && !why.is_gone(), "{why}");
    assert!(why.to_string().contains("name conflicts"), "{why}");
}

#[tokio::test]
async fn scaling_sends_the_version_and_keeps_the_rest_of_the_spec() {
    let service = json!({
        "Version": { "Index": 7 },
        "Spec": { "Name": "vm", "Mode": { "Replicated": { "Replicas": 1 } } },
    });
    let engine = Fake::answering(&[(200, service.clone()), (200, Value::Null), (200, service)]);
    engine.scale("vm", 0).await.expect("scaled");
    let update = &engine.asked()[1];
    assert_eq!(update.path, "/services/vm/update?version=7");
    let spec = update.body.as_ref().expect("a spec");
    assert_eq!(spec["Mode"]["Replicated"]["Replicas"], 0);
    assert_eq!(spec["Name"], "vm");
    engine.scale("vm", 1).await.expect("nothing to do");
    assert_eq!(engine.calls().len(), 3);
}

#[tokio::test]
async fn a_secret_that_exists_is_used() {
    let engine = Fake::answering(&[
        (409, json!({ "message": "exists" })),
        (200, json!({ "ID": "s1" })),
    ]);
    let id = engine.keep_sealed("vm-1", &json!({}), b"hush").await;
    assert_eq!(id.expect("the id"), "s1");
    let sent = engine.asked()[0].body.clone().expect("a body");
    assert_eq!(sent["Data"], "aHVzaA==");
}

#[tokio::test]
async fn removing_what_is_gone_is_fine() {
    let engine = Fake::answering(&[(404, json!({ "message": "no" })), (500, json!({}))]);
    engine.remove("/services/vm".into()).await.expect("gone");
    engine.remove("/services/vm".into()).await.expect_err("500");
}

#[tokio::test]
async fn tasks_are_read_with_their_state_and_error() {
    let engine = Fake::answering(&[(
        200,
        json!([{
            "ID": "t1", "ServiceID": "s1", "NodeID": "", "DesiredState": "running",
            "CreatedAt": "2026-12-22T00:00:00Z",
            "Status": { "State": "pending", "Err": "no suitable node" },
        }]),
    )]);
    let tasks = engine.tasks(json!({ "label": ["a=b"] })).await;
    let task = &tasks.expect("tasks")[0];
    assert_eq!(
        (task.state(), task.node()),
        (&losos_states::State::Pending, &None)
    );
    assert_eq!(*task.error(), "no suitable node");
    assert_eq!(task.exit_code(), None);
}

/// The real client against a real socket: the path, the JSON body, and an
/// answer longer than a log call keeps.
#[tokio::test]
async fn the_socket_carries_a_call_and_cuts_a_long_log() {
    let folder = std::env::temp_dir().join(format!("losos-engine-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let path = folder.join("docker.sock");
    let _ = std::fs::remove_file(&path);
    let listener = tokio::net::UnixListener::bind(&path).expect("a socket");
    let app = axum::Router::new()
        .route(
            "/services/create",
            axum::routing::post(|body: axum::Json<Value>| async move {
                axum::Json(json!({ "ID": body["Name"] }))
            }),
        )
        .route(
            "/services/{name}/logs",
            axum::routing::get(|| async { "x".repeat(100_000) }),
        );
    tokio::spawn(async move { axum::serve(listener, app).await });

    let engine = Socket::at(&path).expect("a client");
    let id = engine.create_service(json!({ "Name": "vm" })).await;
    assert_eq!(id.expect("created"), "vm");
    let log = engine.service_logs("vm", 10, 1000).await.expect("a log");
    assert_eq!(log.len(), 1000);
    let gone = engine.scale("vm", 1).await.expect_err("no such route");
    assert!(gone.is_gone(), "{gone}");

    std::fs::remove_dir_all(&folder).expect("cleaned up");
    let away = engine.scale("vm", 1).await.expect_err("no socket");
    assert!(matches!(away, EngineError::Unreachable(_)), "{away}");
}
