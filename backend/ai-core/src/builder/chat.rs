//! What Ollama is asked for one turn of a build.

use alloc::string::String;

use serde_json::{json, Value};

use super::{Config, Limit, Request};

/// An answer and what is wrong with it, for the model's next turn.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(note), new)]
pub struct Repair {
    answer: String,
    note: String,
}

impl Config {
    /// The body of Ollama's `POST /api/chat` for one build, or for its next
    /// turn when `repair` names what the last answer got wrong.
    #[must_use]
    pub fn chat_body(&self, req: &Request, repair: Option<&Repair>) -> Value {
        let mut messages = req.kind().messages();
        messages.push(json!({ "role": "user", "content": req.message() }));
        if let Some(repair) = repair {
            let shown = Limit::RepairChars.cut(&repair.answer);
            messages.push(json!({ "role": "assistant", "content": shown }));
            messages.push(json!({ "role": "user", "content": repair.note }));
        }
        json!({
            "model": self.model(),
            "stream": true,
            "messages": messages,
            // Qwen 3.5 thinks unless told not to: thousands of tokens before
            // a widget, and those count against `num_predict`, so a long think
            // left no room for the code. The box's own checks are the second
            // look; the model writes straight away.
            "think": false,
            "options": {
                "num_ctx": self.context(),
                "num_predict": Limit::AnswerTokens.value(),
                // Low, so the model keeps to the contract.
                "temperature": 0.2,
            },
        })
    }
}
