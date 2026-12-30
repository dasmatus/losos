//! What a row says, for every way a deploy and its account's Docker stand.

use crate::{Deploy, Deployed, Docker, Listing, Stacks};
use alloc::vec::Vec;
use serde_json::{json, Value};

/// One answer for every account, or none.
struct Canned(Option<Stacks>);

impl Docker for Canned {
    fn stacks(&self, _account: &str) -> Option<Stacks> {
        self.0.clone()
    }
}

fn service(stack: &str, running: u64, wanted: u64) -> Value {
    json!({
        "ID": stack,
        "Spec": { "Labels": { "com.docker.stack.namespace": stack } },
        "ServiceStatus": { "RunningTasks": running, "DesiredTasks": wanted, "CompletedTasks": 0 }
    })
}

fn failed(stack: &str, at: &str, error: &str) -> Value {
    json!({ "ServiceID": stack, "Status": { "State": "failed", "Timestamp": at, "Err": error } })
}

fn grafana(deploy: &Value) -> Deployed {
    let record = json!({
        "id": "ins-1", "kind": "service", "name": "Grafana", "runAs": "shared",
        "values": { "port": 13000, "frontPort": 30004, "GF_SECURITY_ADMIN_PASSWORD": "hunter2" }
    });
    Deployed::service(&record, |id| {
        assert_eq!(id, "ins-1");
        Deploy::parse(deploy)
    })
    .unwrap()
}

/// The state and message of the one row.
fn stands(deploy: &Value, docker: Option<Stacks>) -> (Value, Value) {
    let answer = Listing::of(&[grafana(deploy)], &Canned(docker)).json();
    let row = answer["services"][0].clone();
    (row["state"].clone(), row["message"].clone())
}

fn up(running: u64, wanted: u64, tasks: &[Value]) -> Stacks {
    let services = json!([
        service("store-ins-1", running, wanted),
        service("app-x", 1, 1)
    ]);
    Stacks::parse(&services, &json!(tasks))
}

#[test]
fn a_running_service_says_where_its_page_is_and_none_of_its_settings() {
    let found = Vec::from([grafana(&json!({ "phase": "running" }))]);
    let answer = Listing::of(&found, &Canned(Some(up(1, 1, &[])))).json();
    assert_eq!(
        answer,
        json!({ "services": [{
            "key": "service:ins-1", "kind": "service", "id": "ins-1", "name": "Grafana",
            "runAs": "shared", "state": "running", "message": null, "frontPort": 30004
        }]})
    );
}

#[test]
fn an_app_without_a_port_of_its_own_has_no_page() {
    let mut row = json!({
        "release": "x", "title": null, "runAs": "notshared", "frontPort": 30001,
        "appPort": null, "phase": "running", "message": null
    });
    let docker = Canned(Some(up(1, 1, &[])));
    let read = |row: &Value| {
        let found = Vec::from([Deployed::app(row).unwrap()]);
        Listing::of(&found, &docker).json()["services"][0].clone()
    };
    let bare = read(&row);
    assert_eq!(
        (&bare["name"], &bare["frontPort"]),
        (&json!("x"), &Value::Null)
    );
    assert_eq!(
        (&bare["key"], &bare["state"]),
        (&json!("app:x"), &json!("running"))
    );
    row["appPort"] = 8080.into();
    assert_eq!(read(&row)["frontPort"], 30001);
}

#[test]
fn only_services_of_the_store_are_listed() {
    let mcp = json!({ "id": "ins-2", "kind": "mcp", "name": "Files" });
    assert!(Deployed::service(&mcp, |_| Deploy::default()).is_none());
}

#[test]
fn a_service_that_keeps_ending_is_failed_and_says_why() {
    let running = json!({ "phase": "running" });
    let once = [failed(
        "store-ins-1",
        "2026-12-30T10:00:00Z",
        "task: non-zero exit (1)",
    )];
    assert_eq!(stands(&running, Some(up(0, 1, &once))).0, "starting");
    let twice = [
        failed(
            "store-ins-1",
            "2026-12-30T10:00:20Z",
            "task: non-zero exit (2)",
        ),
        failed(
            "store-ins-1",
            "2026-12-30T10:00:00Z",
            "task: non-zero exit (1)",
        ),
    ];
    let (state, message) = stands(&running, Some(up(0, 1, &twice)));
    assert_eq!(state, "failed");
    assert_eq!(message, "It keeps stopping by itself (exit code 2).");
    // It came up again: what ended before is history.
    assert_eq!(
        stands(&running, Some(up(1, 1, &twice))),
        (json!("running"), Value::Null)
    );
}

#[test]
fn without_a_stack_the_last_start_says_how_it_stands() {
    let none = || Some(Stacks::default());
    let refused = json!({ "phase": "failed", "message": "No such image." });
    assert_eq!(stands(&Value::Null, none()).0, "starting");
    assert_eq!(
        stands(&json!({ "phase": "installing" }), none()).0,
        "preparing"
    );
    assert_eq!(stands(&json!({ "phase": "running" }), none()).0, "stopped");
    assert_eq!(
        stands(&refused, none()),
        (json!("failed"), json!("No such image."))
    );
}

#[test]
fn an_update_that_went_back_still_runs_and_says_so() {
    let back = json!({ "phase": "failed", "message": "The box went back." });
    assert_eq!(
        stands(&back, Some(up(1, 1, &[]))),
        (json!("running"), json!("The box went back."))
    );
}

#[test]
fn a_docker_that_does_not_answer_is_not_a_service_that_stopped() {
    assert_eq!(stands(&json!({ "phase": "running" }), None).0, "unknown");
    assert_eq!(
        stands(&json!({ "phase": "installing" }), None).0,
        "preparing"
    );
    assert_eq!(stands(&json!({ "phase": "removing" }), None).0, "removing");
}
