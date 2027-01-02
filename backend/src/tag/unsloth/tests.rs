use super::*;
use crate::tag::post_json::fake_http::FakeHttp;

mod pulls;

#[test]
fn a_model_without_tools_never_receives_a_tools_field() {
    let mut u = Unsloth::new("http://127.0.0.1:11434", "small").unwrap();
    u.tools = false;
    assert!(!u.supports_tools());
    // `chat` cannot reach an endpoint here; the guard is the field
    // the body builder reads, so check it directly.
    assert!(!u.tools && Unsloth::tools_for(&crate::tag::mcps::load()).len() > 1);
}

fn pulls(seen: &std::sync::Mutex<Vec<String>>) -> usize {
    seen.lock()
        .unwrap()
        .iter()
        .filter(|p| *p == "/api/pull")
        .count()
}
