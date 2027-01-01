use super::*;

fn st(state: &str) -> Status {
    Status {
        context: "c".into(),
        state: State::read(state),
        description: String::new(),
        target_url: String::new(),
        creator: String::new(),
        created: String::new(),
        updated: String::new(),
    }
}

#[test]
fn combined_states() {
    assert_eq!(Status::combined(&[]), "none");
    assert_eq!(Status::combined(&[st("success"), st("running")]), "pending");
    assert_eq!(Status::combined(&[st("pending"), st("failure")]), "failure");
    assert_eq!(Status::combined(&[st("success"), st("warning")]), "success");
    assert_eq!(Status::combined(&[st("success"), st("skipped")]), "success");
}

#[test]
fn odd_statuses_are_refused() {
    let s = |state: &str, url: &str| NewStatus {
        state: State::read(state),
        context: "x".into(),
        description: String::new(),
        target_url: url.into(),
    };
    assert!(s("done", "").fault().is_some());
    assert!(s("success", "javascript:alert(1)").fault().is_some());
    assert!(s("skipped", "").fault().is_none());
    assert!(s("success", "https://example.org/x").fault().is_none());
}

#[test]
fn a_status_without_a_context_is_the_default_one() {
    let read = |text: &str| serde_json::from_str::<NewStatus>(text).unwrap();
    let bare = read(r#"{"state":"success","target_url":"/ci/runs/1"}"#);
    assert_eq!(bare.kept_context(), "default");
    assert_eq!(bare.target_url, "/ci/runs/1");
    let named = read(r#"{"state":"success","context":" CI / build "}"#);
    assert_eq!(named.kept_context(), "CI / build");
}
