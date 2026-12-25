//! The edge's queue, over a curl that answers as an edge does.

use super::*;
use crate::edge_call::fake_curl::{Called, FakeCurl};
use crate::edge_call::recorder::Recorder;
use losos_states::State;

struct Queue;

impl Queue {
    fn of(curl: &FakeCurl) -> Edge {
        Edge {
            config: EdgeConfig {
                path_file: curl.path().with_file_name("no-path"),
                none_file: curl.path().with_file_name("no-none"),
                registrar_url: "http://edge.local:8443".into(),
                appliance_id: "mattbox".into(),
                token_file: Some(curl.holding("token", "secret-token\n")),
                curl: curl.path(),
            },
        }
    }

    fn report() -> Report {
        Report::build()
            .log("building\n".into())
            .state(Some(State::Failure))
            .exit_code(Some(101))
            .outputs(json!({ "out-put": "1", "none": null }).as_object().cloned())
            .done()
    }
}

#[test]
fn reports_jobs_and_cancels_go_over_graphql() {
    let said = json!({ "data": {
        "ciUpdate": { "cancel": true },
        "ciCancel": true,
        "ciJobs": { "jobs": [{
            "id": "j1", "state": "running", "runner": "boxb", "exitCode": null,
            "createdAt": 1, "startedAt": 2, "finishedAt": null, "outputs": null,
            "log": "hi", "logLen": 2,
        }] },
    } });
    let curl = FakeCurl::new().answers(Called::Graph, 200, &said.to_string());
    let edge = Queue::of(&curl);
    assert!(edge.update("j1", &Queue::report()).unwrap());
    edge.cancel("j1").unwrap();
    let jobs = edge.jobs(&[("j1".into(), 7)]).unwrap();
    assert_eq!((jobs[0].log_len(), jobs[0].exit_code()), (2, None));
    assert_eq!(curl.times(Called::Graph), 3);
    assert_eq!(curl.times(Called::Route), 0);
    assert!(!curl.told(Called::Graph).contains("secret-token"));
}

#[test]
fn an_old_edge_is_asked_on_its_routes_and_a_silent_one_once() {
    let curl = FakeCurl::new().answers(Called::Graph, 404, "").answers(
        Called::Route,
        200,
        r#"{"cancel":false}"#,
    );
    assert!(!Queue::of(&curl).update("j1", &Queue::report()).unwrap());
    let given = curl.given(Called::Route);
    assert_eq!(
        (&given["id"], &given["exitCode"]),
        (&json!("j1"), &json!(101))
    );
    assert_eq!(given["token"], "secret-token");

    let silent = FakeCurl::new().answers(Called::Route, 200, "{}");
    assert!(Queue::of(&silent).cancel("j1").is_err());
    assert_eq!(silent.times(Called::Route), 0);
}

#[test]
fn a_job_the_edge_no_longer_has_is_cancelled_enough() {
    let gone = json!({ "message": "no such job", "extensions": { "status": 404 } });
    let said = json!({ "data": null, "errors": [gone] }).to_string();
    let curl = FakeCurl::new().answers(Called::Graph, 200, &said);
    Queue::of(&curl).cancel("j1").unwrap();
    assert_eq!(curl.times(Called::Route), 0);
}

#[test]
fn a_claim_and_a_commit_stay_on_their_routes() {
    let curl = FakeCurl::new().answers(Called::Route, 204, "");
    assert!(Queue::of(&curl).claim(true, 5).unwrap().is_none());
    assert_eq!(curl.times(Called::Graph), 0);
    for path in ["submit", "claim", "artifact/put", "artifact/take"] {
        assert!(Recorder::kept("POST", &format!("/ci/{path}")), "{path}");
    }
}

#[tokio::test]
async fn the_schema_takes_what_the_box_sends() {
    let mut full = serde_json::to_value(Queue::report()).unwrap();
    full["id"] = json!("j1");
    let mut bare = serde_json::to_value(Report::default()).unwrap();
    bare["id"] = json!("j1");
    for (path, body) in [
        ("/ci/update", full),
        ("/ci/update", bare),
        (
            "/ci/jobs",
            json!({ "jobs": [{ "id": "j1", "logFrom": 7 }] }),
        ),
        ("/ci/cancel", json!({ "id": "j1" })),
    ] {
        Recorder::takes("POST", path, Some(body)).await;
    }
}
