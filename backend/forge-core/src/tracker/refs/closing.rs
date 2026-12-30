//! The closing words: what a commit or a pull request says it does to the
//! issues named after the word.

/// What a closing word says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Closing {
    /// `Fixes`, `Closes` and `Resolves`: the issue is finished.
    Finishes,
    /// `Replaces`: an issue is finished, and a pull request is closed in
    /// favour of this one.
    Replaces,
}

impl Closing {
    /// What `word`, in lower case, says; `None` for any other word.
    pub(super) fn of_word(word: &str) -> Option<Closing> {
        match word {
            "close" | "closes" | "closed" | "closing" | "fix" | "fixes" | "fixed" | "fixing"
            | "resolve" | "resolves" | "resolved" | "resolving" => Some(Closing::Finishes),
            "replace" | "replaces" | "replaced" | "replacing" => Some(Closing::Replaces),
            _ => None,
        }
    }
}
