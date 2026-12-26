//! What can be wrong in a JSON file, by the sentence it is told with.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slip {
    /// Anything else no JSON reader takes.
    Syntax,
    Quote,
    /// A field whose name is not in double quotes.
    Name,
    Colon,
    Comma,
    /// A comma before the closing bracket.
    LastComma,
    Value,
    /// A word that is neither a number nor `true`, `false` or `null`.
    Word,
    /// A bracket that is not closed.
    Open,
    /// A bracket that closes nothing.
    Close,
    /// Something after the end.
    After,
    /// A name the object has already.
    Twice,
}

impl Slip {
    pub(crate) fn all() -> [Slip; 12] {
        [
            Slip::Syntax,
            Slip::Quote,
            Slip::Name,
            Slip::Colon,
            Slip::Comma,
            Slip::LastComma,
            Slip::Value,
            Slip::Word,
            Slip::Open,
            Slip::Close,
            Slip::After,
            Slip::Twice,
        ]
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Slip::Syntax => "settingsHelp.json.syntax",
            Slip::Quote => "settingsHelp.json.quote",
            Slip::Name => "settingsHelp.json.name",
            Slip::Colon => "settingsHelp.json.colon",
            Slip::Comma => "settingsHelp.json.comma",
            Slip::LastComma => "settingsHelp.json.lastComma",
            Slip::Value => "settingsHelp.json.value",
            Slip::Word => "settingsHelp.json.word",
            Slip::Open => "settingsHelp.json.open",
            Slip::Close => "settingsHelp.json.close",
            Slip::After => "settingsHelp.json.after",
            Slip::Twice => "settingsHelp.json.twice",
        }
    }
}
