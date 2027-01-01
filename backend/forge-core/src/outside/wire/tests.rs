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
fn a_question_about_a_site_leads_nowhere_else() {
    let read = |host: &str, path: &str, token: &str| {
        let source = serde_json::json!({ "site": "gitlab", "host": host, "path": "a/b" });
        let line =
            serde_json::json!({ "ask": "page", "source": source, "path": path, "token": token });
        Ask::read(&alloc::format!("{line}"))
    };
    let token = "glpat-0123456789";
    assert!(read("gitlab.com", "/projects/a%2Fb", token).is_some());
    assert!(read("gitlab.com", ".evil.example/", token).is_none());
    assert!(read("gitlab.com", "/a\nurl", token).is_none());
    assert!(read("gitlab.com", "/a", "x\"\nurl = \"y\"").is_none());
    assert!(read("localhost", "/a", token).is_none());
    assert!(read("x.org@127.0.0.1", "/a", token).is_none());
    let code = |path: &str| {
        let source = serde_json::json!({ "site": "git", "host": "x.org", "path": path });
        let line = serde_json::json!({ "ask": "code", "source": source, "token": null });
        Ask::read(&alloc::format!("{line}"))
    };
    assert!(code("dasmatus/losos").is_some());
    assert!(code("a/../b").is_none());
    assert!(code("--upload-pack=x").is_none());
}
