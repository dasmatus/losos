use super::GitHubCall;
use serde_json::{json, Value};

#[test]
fn each_call_has_its_headers() {
    assert_eq!(
        GitHubCall::form("a=1&b=2"),
        "header = \"Accept: application/json\"\ndata = \"a=1&b=2\"\n"
    );
    let get = "header = \"Accept: application/json\"\n\
               header = \"Authorization: Bearer t0k\"\n\
               header = \"X-GitHub-Api-Version: 2022-11-28\"\n";
    assert_eq!(GitHubCall::get("t0k"), get);
    assert_eq!(
        GitHubCall::post("t0k").strip_prefix(get),
        Some("header = \"Content-Type: application/json\"\n")
    );
}

#[test]
fn an_answer_is_a_body_and_a_status() {
    assert_eq!(
        GitHubCall::answer(b"{\"id\":\n1}\n201"),
        (201, json!({"id": 1}))
    );
    assert_eq!(GitHubCall::answer(b"<html>\n502"), (502, Value::Null));
    assert_eq!(GitHubCall::answer(b"204"), (204, Value::Null));
    assert_eq!(GitHubCall::answer(b""), (0, Value::Null));
}

#[test]
fn a_failure_names_the_reason_without_curl() {
    assert_eq!(
        GitHubCall::unreachable(b"curl: (6) Could not resolve host\n"),
        "Could not reach GitHub: (6) Could not resolve host"
    );
}
