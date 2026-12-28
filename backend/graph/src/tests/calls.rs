//! The call a field's arguments make.

use serde_json::json;

use super::Recorder;
use crate::Payload;

#[tokio::test]
async fn arguments_fill_the_path_the_query_and_the_body() {
    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    recorder
        .ask(r#"{ job(id: "a/../b?c", from: 7) { mode } }"#, json!({}))
        .await;
    let call = recorder.only_call();
    assert_eq!(*call.target(), "/api/jobs/a%2F..%2Fb%3Fc?from=7");
    assert_eq!(*call.pattern(), "/api/jobs/{id}");

    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    let input = json!({ "name": "x", "size": null });
    recorder
        .ask(
            "mutation($in: SaveInput!) { save(input: $in) { mode } }",
            json!({ "in": input }),
        )
        .await;
    assert_eq!(*recorder.only_call().payload(), Payload::Json(input));

    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    recorder
        .ask(r#"mutation { apply(text: "{ }") { mode } }"#, json!({}))
        .await;
    assert_eq!(
        *recorder.only_call().payload(),
        Payload::Text("{ }".to_string())
    );
}

#[tokio::test]
async fn a_path_argument_cannot_name_another_route() {
    for id in ["", ".", ".."] {
        let recorder = Recorder::new(200, json!({ "mode": "a" }));
        let answer = recorder
            .ask(
                "query($id: String!) { job(id: $id) { mode } }",
                json!({ "id": id }),
            )
            .await;
        assert_eq!(answer["errors"][0]["extensions"]["status"], 400, "{id:?}");
        assert!(recorder.calls.lock().unwrap().is_empty());
    }
}

#[tokio::test]
async fn a_tail_argument_keeps_its_slashes_and_the_rest_goes_to_the_query() {
    let ask = r#"mutation($path: String!) { removePage(path: $path, sha: "a b") { mode } }"#;
    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    recorder.ask(ask, json!({ "path": "docs/a b" })).await;
    let call = recorder.only_call();
    assert_eq!(*call.target(), "/api/pages/docs/a%20b?sha=a%20b");
    assert_eq!(*call.pattern(), "/api/pages/{path:.*}");
    assert_eq!(*call.payload(), Payload::None);
    for path in ["", "docs/", "docs//a", "docs/../a", "./a"] {
        let recorder = Recorder::new(200, json!({ "mode": "a" }));
        let answer = recorder.ask(ask, json!({ "path": path })).await;
        assert!(answer["errors"].is_array(), "{path:?}: {answer}");
        assert!(recorder.calls.lock().unwrap().is_empty());
    }
}

#[tokio::test]
async fn a_post_that_only_reads_is_a_query_with_a_body() {
    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    recorder
        .ask(
            r#"{ find(input: { name: "x" }, page: 2) { mode } }"#,
            json!({}),
        )
        .await;
    let call = recorder.only_call();
    assert_eq!(
        (call.method().as_str(), call.target().as_str()),
        ("POST", "/api/find?page=2")
    );
    assert_eq!(*call.payload(), Payload::Json(json!({ "name": "x" })));
}
