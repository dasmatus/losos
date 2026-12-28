//! One streamed answer, read chunk by chunk: when to keep reading, when to
//! give up on the reasoning and ask again plainly, and when it is done.

use crate::{Budget, Chunk, Mode, Repeats};
use alloc::string::{String, ToString};

/// What the caller does next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Keep reading.
    More,
    /// Stop this stream and ask again in [`Mode::Plain`]: the reasoning
    /// looped, ran past its budget, or left no answer.
    Again,
    /// The answer is complete, or was cut where it began to repeat.
    Done,
}

/// The state of one answer.
#[derive(Debug, Clone)]
pub struct Turn {
    mode: Mode,
    reasoning: String,
    thought: u32,
    answer: String,
    repeated: bool,
}

impl Turn {
    #[must_use]
    pub fn new(mode: Mode) -> Turn {
        Turn {
            mode,
            reasoning: String::new(),
            thought: 0,
            answer: String::new(),
            repeated: false,
        }
    }

    /// How this turn asks.
    #[must_use]
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The answer so far.
    #[must_use]
    pub fn answer(&self) -> &str {
        &self.answer
    }

    /// The answer was cut where it began to repeat itself.
    #[must_use]
    pub fn repeated(&self) -> bool {
        self.repeated
    }

    /// Still reasoning: thoughts but no answer yet.
    #[must_use]
    pub fn thinking(&self) -> bool {
        self.answer.is_empty() && self.thought > 0
    }

    /// Read one chunk. Ollama streams about one token per chunk, so the
    /// reasoning's budget counts chunks that carried reasoning.
    pub fn take(&mut self, chunk: &Chunk) -> Step {
        if !chunk.thinking().is_empty() && self.answer.is_empty() {
            self.thought += 1;
            self.reasoning.push_str(chunk.thinking());
            let spent = self.thought >= Budget::Thinking.tokens();
            if spent || Repeats::cut(&self.reasoning).is_some() {
                return self.again();
            }
        }
        if !chunk.text().is_empty() {
            self.answer.push_str(chunk.text());
            if let Some(at) = Repeats::cut(&self.answer) {
                self.answer.truncate(at);
                self.repeated = true;
                return self.finish();
            }
        }
        if chunk.done() {
            if self.answer.trim().is_empty() {
                return self.again();
            }
            return self.finish();
        }
        Step::More
    }

    fn again(&mut self) -> Step {
        match self.mode {
            Mode::Thinking => Step::Again,
            Mode::Plain => self.finish(),
        }
    }

    fn finish(&mut self) -> Step {
        self.answer = self.answer.trim().to_string();
        Step::Done
    }
}

#[cfg(test)]
mod tests;
