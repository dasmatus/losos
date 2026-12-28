//! The rules of Build with AI.

mod answers;
mod builds;
mod chat;
mod drift;
mod notes;
mod problems;
mod reports;
mod requests;
mod settings;
mod stream;
mod weighing;

use alloc::string::{String, ToString};

use serde_json::{json, Value};

use super::{Answer, Config, Kind, Limit, Streamed};

/// What the tests share.
struct Given;

impl Given {
    fn prompt(prompt: &str) -> Value {
        json!({ "prompt": prompt })
    }

    /// The longest app name, as lososd passes it.
    fn name_chars() -> usize {
        60
    }

    fn answer(text: &str, kind: Kind) -> Answer {
        Answer::parse(text, kind, Self::name_chars())
    }

    fn config() -> Config {
        Config::build()
            .url("http://127.0.0.1:11434".into())
            .model(Config::default_model().into())
            .context(8192)
            .try_wait(core::time::Duration::from_secs(1))
            .done()
    }

    fn streamed(text: &str) -> Streamed {
        Streamed::build()
            .text(text.into())
            .at_limit(false)
            .looped(false)
            .done()
    }

    /// One line of what Ollama streams.
    fn piece(text: &str) -> String {
        json!({ "message": { "role": "assistant", "content": text }, "done": false }).to_string()
    }
}

#[test]
fn a_kind_has_a_prompt_of_seven_turns() {
    for kind in [Kind::Widget, Kind::App] {
        assert_eq!(kind.messages().len(), 7, "{kind:?}");
        assert!(
            kind.prompt().len() / 3 < Limit::AnswerTokens.value(),
            "{kind:?}"
        );
    }
}
