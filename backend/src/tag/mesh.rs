//! Asking the mesh's head, the fallback a turn asks when the box cannot
//! answer. The question and the reading of its answer are
//! `losos_ai_core::tag::mesh`'s.

pub(super) use losos_ai_core::tag::mesh::MeshHead;

use super::post_json::PostJson;

/// One question to the mesh's head.
pub(super) struct MeshTurn<'a>(pub(super) MeshHead<'a>);

impl MeshTurn<'_> {
    /// One non-streaming turn.
    pub(super) fn answer(&self, prompt: &str) -> Result<String, String> {
        let answer = PostJson::new(&self.0.address(), &self.0.question(prompt), 1700)
            .answer(MeshHead::most_bytes())
            .map_err(|e| format!("the mesh head did not answer: {e}"))?;
        MeshHead::read(&answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tag::post_json::fake_http::FakeHttp;
    use losos_ai_core::tag::Limit;
    use serde_json::json;

    struct Head;

    impl Head {
        fn asked(server: &FakeHttp) -> Result<String, String> {
            MeshTurn(MeshHead {
                url: &server.url(),
                model: "m",
            })
            .answer("which ferry?")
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
}
