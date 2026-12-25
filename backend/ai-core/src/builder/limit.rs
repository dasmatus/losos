//! How much of everything a build may hold.

use alloc::string::String;

/// The numbers a build is held to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// The longest answer, in tokens. A widget the model writes is about
    /// 250, an app 500 to 1,500; this stops a model that repeats itself.
    AnswerTokens = 4096,
    /// Longest description, in characters.
    PromptChars = 2000,
    /// The largest widget or app to change, its files together, in bytes.
    /// Code runs about 3.5 bytes to a token, so this is some 3,000 tokens:
    /// what the default context has room for beside the prompt and answer.
    BaseBytes = 10 * 1024,
    /// Builds kept in memory, newest first.
    KeptBuilds = 10,
    /// Longest summary kept, in characters.
    SummaryChars = 600,
    /// The same line this many times in a row is a model going round in
    /// circles.
    LoopLines = 12,
    /// The most of an answer the model is shown again when it fixes it.
    RepairChars = 6000,
    /// Lines of each list in a try report.
    ReportLines = 40,
    /// Characters of each line in a try report.
    ReportChars = 200,
}

impl Limit {
    /// The number itself.
    #[must_use]
    pub fn value(self) -> usize {
        self as usize
    }

    /// The first characters of `text`, as many as the limit allows.
    #[must_use]
    pub fn cut(self, text: &str) -> String {
        text.chars().take(self.value()).collect()
    }
}
