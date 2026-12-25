//! The model's answer, read line by line as Ollama streams it.

use alloc::format;
use alloc::string::{String, ToString};

use serde_json::Value;

use super::Limit;

/// One answer from the model.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, with(looped), build)]
pub struct Streamed {
    text: String,
    /// It ran into [`Limit::AnswerTokens`].
    at_limit: bool,
    /// It was cut off for repeating itself.
    looped: bool,
}

/// How many tokens a finished answer took, as Ollama counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Tokens {
    prompt: Option<u64>,
    answer: Option<u64>,
}

/// What one line of the stream said.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, losos_fields::Fields)]
#[fields(get(wrote, cut), copy(finished), build)]
pub struct Heard {
    /// The answer has a new piece.
    wrote: bool,
    /// The answer repeats itself: stop the model and read no further.
    cut: bool,
    /// The model said it was done.
    finished: Option<Tokens>,
}

/// An answer being read.
#[derive(Debug, Clone, Default)]
pub struct Reading {
    text: String,
    at_limit: bool,
    done: bool,
    cut: bool,
    error: Option<String>,
}

impl Reading {
    /// Take one line of NDJSON.
    pub fn take(&mut self, line: &str) -> Heard {
        let mut heard = Heard::default();
        if line.trim().is_empty() {
            return heard;
        }
        let Ok(chunk) = serde_json::from_str::<Value>(line) else {
            self.error = Some(format!(
                "not a chunk: {}",
                line.chars().take(200).collect::<String>()
            ));
            return heard;
        };
        if let Some(error) = chunk["error"].as_str() {
            self.error = Some(error.to_string());
            return heard;
        }
        if let Some(piece) = chunk["message"]["content"].as_str() {
            self.text.push_str(piece);
            heard.wrote = true;
            if piece.contains('\n') && Self::looped(&self.text) {
                self.cut = true;
                heard.cut = true;
                return heard;
            }
        }
        if chunk["done"].as_bool() == Some(true) {
            self.done = true;
            self.at_limit = chunk["done_reason"].as_str() == Some("length");
            heard.finished = Some(Tokens {
                prompt: chunk["prompt_eval_count"].as_u64(),
                answer: chunk["eval_count"].as_u64(),
            });
        }
        heard
    }

    /// Lines of the answer so far.
    #[must_use]
    pub fn lines(&self) -> u32 {
        u32::try_from(self.text.lines().count()).unwrap_or(u32::MAX)
    }

    /// Whether the answer is whole, or was cut on purpose, so how the
    /// program that read it exited says nothing more.
    #[must_use]
    pub fn settled(&self) -> bool {
        self.done || self.cut
    }

    /// The answer, once the stream has ended.
    ///
    /// # Errors
    /// What Ollama said was wrong, or that it stopped short.
    pub fn finish(self) -> Result<Streamed, String> {
        let settled = self.settled();
        if let Some(error) = self.error {
            return Err(format!("ollama: {error}"));
        }
        if !settled {
            return Err("the answer ended before the model said it was done".to_string());
        }
        Ok(Streamed {
            text: self.text,
            at_limit: self.at_limit,
            looped: self.cut,
        })
    }

    /// Whether the answer ends in the same non-blank line
    /// [`Limit::LoopLines`] times.
    #[must_use]
    pub fn looped(text: &str) -> bool {
        let mut lines = text
            .lines()
            .rev()
            .map(str::trim)
            .filter(|line| !line.is_empty());
        let Some(last) = lines.next() else {
            return false;
        };
        let more = Limit::LoopLines.value() - 1;
        lines.take(more).filter(|line| *line == last).count() == more
    }
}
