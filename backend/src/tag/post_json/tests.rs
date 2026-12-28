use super::*;
use crate::tag::post_json::fake_http::FakeHttp;
use serde_json::json;

/// The arguments a process shows every other one, once it runs: ask
/// after its request arrived, since a new process shows none yet.
pub(crate) fn arguments(child: &Child) -> String {
    let shown = std::fs::read(format!("/proc/{}/cmdline", child.id())).unwrap();
    String::from_utf8_lossy(&shown).replace('\0', " ")
}

#[test]
fn the_body_reaches_the_server_and_no_argument() {
    let server = FakeHttp::holding("{}");
    let body = json!({ "messages": [{ "content": "the tax letter" }] });
    let mut child = PostJson::new(&server.url(), &body, 5).start().unwrap();
    assert!(server.next().contains("the tax letter"));
    let shown = arguments(&child);
    assert!(shown.contains("--data-binary @-"), "{shown}");
    assert!(!shown.contains("tax letter"), "{shown}");
    PostJson::stop(&mut child);
}

#[test]
fn a_question_to_the_boxs_model_is_in_no_process_arguments() {
    let server = FakeHttp::holding("data: [DONE]\n\n");
    let model = crate::tag::unsloth::Unsloth::new(&server.url(), "m").unwrap();
    let secret = "my-letter-from-the-tax-office";
    std::thread::scope(|scope| {
        let messages = [json!({ "role": "user", "content": secret })];
        scope.spawn(move || model.chat_messages(&messages, &[], &|_| {}));
        while !server.next().contains(secret) {}
        let told = std::fs::read_dir("/proc")
            .unwrap()
            .filter_map(|entry| std::fs::read(entry.ok()?.path().join("cmdline")).ok())
            .any(|shown| String::from_utf8_lossy(&shown).contains(secret));
        assert!(!told);
    });
}

#[test]
fn an_answer_past_its_size_is_refused() {
    let server = FakeHttp::answering(&"x".repeat(5000));
    let send = |most| PostJson::new(&server.url(), &json!({}), 5).answer(most);
    assert_eq!(send(5000).unwrap().len(), 5000);
    assert_eq!(send(4999), Err("the answer is too long".into()));
}

#[test]
fn an_endless_answer_is_cut_off_at_once() {
    let server = FakeHttp::endless();
    let started = std::time::Instant::now();
    let answer = PostJson::new(&server.url(), &json!({}), 30).answer(100_000);
    assert_eq!(answer, Err("the answer is too long".into()));
    assert!(started.elapsed().as_secs() < 20);
}
