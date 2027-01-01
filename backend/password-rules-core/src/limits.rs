//! How much a script may hold and do, so every password stays cheap to check.

/// The largest of each thing.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub(crate) enum Limit {
    /// Rules in one script.
    Rules = 30,
    /// Characters in a rule's sentence.
    SentenceChars = 160,
    /// Bytes in a script.
    ScriptBytes = 65_536,
    /// Steps one run may take, as Rhai 1.28 counts them: about four times as
    /// many as 1.27 did for the same script.
    Steps = 250_000,
    /// How deep brackets and blocks may stand in each other.
    Depth = 32,
    /// Bytes in a text a rule makes.
    TextBytes = 4096,
    /// Entries in a list or a map.
    Entries = 500,
    /// Names a script may give with `let`.
    Names = 100,
    /// Different patterns in one run.
    Patterns = 40,
    /// Characters in a pattern.
    PatternChars = 1000,
    /// Bytes a pattern may take once it is compiled.
    PatternBytes = 1_000_000,
}

impl Limit {
    pub(crate) fn size(self) -> usize {
        self as usize
    }
}
