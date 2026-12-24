//! What Ollama's `/api/chat` is asked with, per mode.

use alloc::{vec, vec::Vec};
use serde_json::{json, Value};

/// Whether the model reasons before it answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Reason first (`think: true`), then answer.
    Thinking,
    /// Answer at once: the second try after reasoning that ran away.
    Plain,
}

/// Token counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Budget {
    /// The most reasoning one ask may take. Two cores with no GPU write
    /// some ten tokens a second with the small model, so under a minute.
    Thinking = 512,
    /// How far back Ollama's repeat penalty looks.
    RepeatWindow = 256,
}

impl Budget {
    #[must_use]
    pub fn tokens(self) -> u32 {
        self as u32
    }
}

/// The penalties against repeats, the same in both modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Penalty {
    /// On any token already written. Qwen advises up to 2.0 against endless
    /// repeats; above 1.5 Slovak or German answers mix in other languages.
    Presence,
    /// A light one on recent repeats, on top.
    Repeat,
}

impl Penalty {
    #[must_use]
    pub fn value(self) -> f64 {
        match self {
            Penalty::Presence => 1.5,
            Penalty::Repeat => 1.05,
        }
    }
}

impl Mode {
    /// The modes an ask tries in turn: reasoning first only where the
    /// owner turned it on (`losos.ai.thinking`), plain after it or alone.
    #[must_use]
    pub fn order(thinking: bool) -> &'static [Mode] {
        if thinking {
            &[Mode::Thinking, Mode::Plain]
        } else {
            &[Mode::Plain]
        }
    }

    #[must_use]
    pub fn think(self) -> bool {
        self == Mode::Thinking
    }

    /// Qwen 3.5's own advice: 1.0 while reasoning; lower at once, since
    /// the answer should follow the material.
    #[must_use]
    pub fn temperature(self) -> f64 {
        match self {
            Mode::Thinking => 1.0,
            Mode::Plain => 0.7,
        }
    }

    #[must_use]
    pub fn top_p(self) -> f64 {
        match self {
            Mode::Thinking => 0.95,
            Mode::Plain => 0.8,
        }
    }

    /// Text that never belongs in an answer: the prompt's own markers
    /// written back, or a next turn.
    #[must_use]
    pub fn stops() -> Vec<&'static str> {
        vec!["</material>", "\nQuestion:", "<|im_start|>", "<|im_end|>"]
    }

    /// The whole budget: the reasoning's on top of the answer's.
    #[must_use]
    pub fn predict(self, answer_tokens: u32) -> u32 {
        match self {
            Mode::Thinking => answer_tokens + Budget::Thinking.tokens(),
            Mode::Plain => answer_tokens,
        }
    }

    /// Ollama's `options` for an answer of at most `answer_tokens`.
    #[must_use]
    pub fn options(self, context: u32, answer_tokens: u32) -> Value {
        json!({
            "num_ctx": context,
            "num_predict": self.predict(answer_tokens),
            "temperature": self.temperature(),
            "top_p": self.top_p(),
            "top_k": 20,
            "min_p": 0.0,
            "presence_penalty": Penalty::Presence.value(),
            "repeat_penalty": Penalty::Repeat.value(),
            "repeat_last_n": Budget::RepeatWindow.tokens(),
            "stop": Mode::stops(),
        })
    }

    /// The streamed body of `POST /api/chat`.
    #[must_use]
    pub fn chat(
        self,
        model: &str,
        context: u32,
        answer_tokens: u32,
        system: &str,
        user: &str,
    ) -> Value {
        json!({
            "model": model,
            "stream": true,
            "think": self.think(),
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user },
            ],
            "options": self.options(context, answer_tokens),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Budget, Mode};

    #[test]
    fn thinking_reasons_within_a_bound_and_plain_does_not_reason() {
        let body = Mode::Thinking.chat("qwen3.5:0.8b", 12288, 700, "sys", "user");
        assert_eq!(body["think"], true);
        assert_eq!(body["stream"], true);
        assert_eq!(
            body["options"]["num_predict"],
            700 + Budget::Thinking.tokens()
        );
        assert_eq!(body["options"]["presence_penalty"], 1.5);
        assert_eq!(body["options"]["top_k"], 20);
        assert!(body["options"]["stop"]
            .as_array()
            .is_some_and(|stops| !stops.is_empty()));
        let plain = Mode::Plain.chat("qwen3.5:0.8b", 12288, 700, "sys", "user");
        assert_eq!(plain["think"], false);
        assert_eq!(plain["options"]["num_predict"], 700);
        assert_eq!(plain["messages"][1]["content"], "user");
    }
}
