use super::*;
use crate::tag::post_json::fake_http::FakeHttp;
use losos_ai_core::tag::Limit;
use serde_json::json;

struct Head;

impl Head {
    fn asked(server: &FakeHttp) -> Result<String, String> {
        MeshTurn(MeshHead::new(&server.url(), "m")).answer("which ferry?")
    }

    fn saying(text: &str) -> FakeHttp {
        let answer = json!({ "choices": [{ "message": { "content": text } }] });
        FakeHttp::answering(&answer.to_string())
    }
}

#[test]
fn a_long_answer_is_cut_to_a_turns_length() {
    let most = Limit::AnswerChars.count();
    let server = Head::saying(&"é".repeat(most + 5));
    assert_eq!(Head::asked(&server).unwrap().chars().count(), most);
}

#[test]
fn a_head_that_never_stops_answering_is_hung_up_on() {
    let refused = Head::asked(&FakeHttp::endless()).unwrap_err();
    assert!(refused.contains("too long"), "{refused}");
}
