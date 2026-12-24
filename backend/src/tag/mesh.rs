//! The mesh's head, the fallback a turn asks when the box cannot answer: an
//! OpenAI-compatible endpoint the edge runs for a model group, never a
//! hosted service.

use serde_json::{json, Value};

use super::post_json::PostJson;
use super::queue::MAX_ANSWER_CHARS;

/// The mesh's head for one model: the llama.cpp server the edge runs for a
/// model group, answering `/chat/completions`.
pub(super) struct MeshHead<'a> {
    /// The endpoint, without the `/chat/completions` path.
    pub url: &'a str,
    /// The model the head serves.
    pub model: &'a str,
}

impl MeshHead<'_> {
    /// The most bytes of an answer: it comes from another machine, and one
    /// turn's text with its reasoning is far below this.
    fn most_bytes() -> usize {
        4 * 1024 * 1024
    }

    /// One non-streaming turn.
    pub(super) fn turn(&self, prompt: &str) -> Result<String, String> {
        let url = format!("{}/chat/completions", self.url.trim_end_matches('/'));
        let call = json!({
            "model": self.model,
            "stream": false,
            "messages": [
                { "role": "system", "content": "You are LosOS Tag. Answer from the material alone." },
                { "role": "user", "content": prompt },
            ],
        });
        let answer = PostJson::new(&url, &call, 1700)
            .answer(Self::most_bytes())
            .map_err(|e| format!("the mesh head did not answer: {e}"))?;
        let answer: Value = serde_json::from_slice(&answer)
            .map_err(|e| format!("the mesh answer was not JSON: {e}"))?;
        answer["choices"][0]["message"]["content"]
            .as_str()
            .map(|text| text.chars().take(MAX_ANSWER_CHARS).collect())
            .ok_or_else(|| "the mesh head answered nothing".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tag::post_json::fake_http::FakeHttp;

    struct Head;

    impl Head {
        fn asked(server: &FakeHttp) -> Result<String, String> {
            MeshHead {
                url: &server.url(),
                model: "m",
            }
            .turn("which ferry?")
        }

        fn saying(text: &str) -> FakeHttp {
            let answer = json!({ "choices": [{ "message": { "content": text } }] });
            FakeHttp::answering(&answer.to_string())
        }
    }

    #[test]
    fn a_long_answer_is_cut_to_a_turns_length() {
        let server = Head::saying(&"é".repeat(MAX_ANSWER_CHARS + 5));
        assert_eq!(
            Head::asked(&server).unwrap().chars().count(),
            MAX_ANSWER_CHARS
        );
    }

    #[test]
    fn a_head_that_never_stops_answering_is_hung_up_on() {
        let refused = Head::asked(&FakeHttp::endless()).unwrap_err();
        assert!(refused.contains("too long"), "{refused}");
    }
}
