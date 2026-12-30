use super::{Answer, Ask};

#[test]
fn a_question_and_an_answer_go_over_a_line() {
    let ask = Ask::Picture {
        url: "https://example.org/a.png".into(),
    };
    assert_eq!(Ask::read(&ask.line()), Some(ask));
    assert_eq!(Ask::read("{\"ask\":\"shell\"}"), None);

    let answer = Answer::of(200, b"a\nb".to_vec());
    let mut raw = answer.head().into_bytes();
    raw.push(b'\n');
    raw.extend_from_slice(answer.body());
    assert_eq!(Answer::read(&raw), Some(answer));
    assert_eq!(Answer::read(b"no line"), None);
}

#[test]
fn a_question_about_github_leads_nowhere_else() {
    let read = |path: &str, token: &str| {
        let line = serde_json::json!({ "ask": "github", "path": path, "token": token });
        Ask::read(&alloc::format!("{line}"))
    };
    let token = "ghp_0123456789abcdefghij";
    assert!(read("/repos/a/b", token).is_some());
    assert!(read(".evil.example/repos", token).is_none());
    assert!(read("/repos/a/b\nurl", token).is_none());
    assert!(read("/repos/a/b", "x\"\nurl = \"y\"").is_none());
    let code = |owner: &str| {
        let source = serde_json::json!({ "owner": owner, "name": "losos" });
        let line = serde_json::json!({ "ask": "code", "source": source, "token": null });
        Ask::read(&alloc::format!("{line}"))
    };
    assert!(code("dasmatus").is_some());
    assert!(code("a/../b").is_none());
    assert!(code("--upload-pack=x").is_none());
}
