use super::{Claimed, EdgeSpec, EdgeUrl, ForgePath, Head, Report, Request};
use alloc::string::{String, ToString};
use losos_states::State;
use serde_json::json;

/// The registrar's `JobSpec` (edge/registrar/src/ci.rs) is camelCase and
/// refuses a job without `timeoutSecs`.
#[test]
fn a_job_goes_to_the_edge_in_the_registrar_s_names() {
    let spec = EdgeSpec {
        name: "CI / test".into(),
        payload: json!({}),
        timeout_secs: 600,
        repo: "matus/site".into(),
        commit: "a".repeat(40),
    };
    let value = serde_json::to_value(&spec).unwrap();
    assert_eq!(value["timeoutSecs"], 600);
    assert!(value.get("timeout_secs").is_none());
    let claimed: Claimed = serde_json::from_value(json!({
        "id": "j1",
        "origin": "boxa",
        "job": value,
        "archive": "",
    }))
    .unwrap();
    assert_eq!(claimed.job.timeout_secs, 600);
}

#[test]
fn an_archive_is_base64_or_refused() {
    let job = json!({ "name": "t", "payload": {}, "timeoutSecs": 1 });
    let claim = |archive: &str| {
        serde_json::from_value::<Claimed>(
            json!({ "id": "j1", "origin": "b", "job": job, "archive": archive }),
        )
    };
    assert_eq!(claim("aGk=").unwrap().archive, b"hi");
    assert!(claim("no!").is_err());
}

#[test]
fn a_report_leaves_out_what_it_does_not_know() {
    let running = Report {
        log: "x".to_string(),
        ..Report::default()
    };
    assert_eq!(
        Request::update("j1", &running).unwrap().to_string(),
        r#"{"log":"x","id":"j1"}"#
    );
    let ended = Report {
        exit_code: Some(1),
        state: Some(State::Failure),
        ..Report::default()
    };
    assert_eq!(
        Request::report("mesh", "j1", &ended).unwrap().to_string(),
        r#"{"log":"","state":"failure","exitCode":1,"kind":"mesh","id":"j1"}"#
    );
}

#[test]
fn the_edge_in_reach_wins_over_the_configured_one() {
    let chosen = |file| EdgeUrl::choose(file, " https://edge.example/ ");
    assert_eq!(
        chosen(Some("A=1\nLOSOS_EDGE_PATH_URL=http://10.0.0.2:8090/\n")),
        Some("http://10.0.0.2:8090".to_string())
    );
    assert_eq!(chosen(None), Some("https://edge.example".to_string()));
    assert_eq!(EdgeUrl::choose(None, "file:///etc"), None::<String>);
}

#[test]
fn a_repository_s_names_stay_one_segment_each() {
    assert_eq!(
        ForgePath::info("a/b", "site", "", "refs/heads/x"),
        "/internal/repos/a%2Fb/site/info?user=&ref=refs%2Fheads%2Fx"
    );
    assert_eq!(
        ForgePath::archive("matus", "..", "abc"),
        "/internal/repos/matus/%2E%2E/archive/abc"
    );
}

#[test]
fn a_header_cannot_start_a_line_of_its_own() {
    assert_eq!(
        Head::text("GET", "/x", &[("Accept", "a")], 3),
        Ok(
            "GET /x HTTP/1.0\r\nHost: localhost\r\nContent-Length: 3\r\nAccept: a\r\n\r\n"
                .to_string()
        )
    );
    assert!(Head::text("GET", "/x", &[("Accept", "a\r\nX: y")], 0).is_err());
}

#[test]
fn a_report_ends_a_job_with_a_word_it_knows_or_an_error() {
    let ended = |word: &str| {
        let report: Report = serde_json::from_value(json!({ "state": word })).unwrap();
        report.ended()
    };
    assert_eq!(ended("cancelled"), Some(State::Cancelled));
    assert_eq!(ended("hibernating"), Some(State::Error));
    assert_eq!(ended("running"), Some(State::Error));
    assert_eq!(Report::default().ended(), None);
}
