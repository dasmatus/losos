//! Text as the tracker reads it: its lines outside code, its words bare.

/// The parts of a text that can name something.
pub(super) struct Prose;

impl Prose {
    /// The lines of `text` outside fenced code blocks.
    pub(super) fn lines(text: &str) -> impl Iterator<Item = &str> {
        let mut fenced = false;
        text.lines().filter(move |l| {
            if l.trim_start().starts_with("```") || l.trim_start().starts_with("~~~") {
                fenced = !fenced;
                return false;
            }
            !fenced
        })
    }

    /// A word without the punctuation around it.
    pub(super) fn bare(word: &str) -> &str {
        word.trim_matches(|c: char| {
            matches!(
                c,
                '(' | ')'
                    | '['
                    | ']'
                    | '{'
                    | '}'
                    | '.'
                    | ','
                    | ';'
                    | ':'
                    | '!'
                    | '?'
                    | '"'
                    | '\''
                    | '`'
                    | '*'
                    | '_'
            )
        })
    }
}
