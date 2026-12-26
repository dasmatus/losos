//! What a value is.

/// What a value is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
    Truth,
    List,
    Map,
    /// Nothing, as a loop or a `let` answers.
    Nothing,
    /// Anything, or not known before the script runs.
    Any,
}

impl Kind {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Kind::Text => "string",
            Kind::Number => "int",
            Kind::Truth => "bool",
            Kind::List => "array",
            Kind::Map => "map",
            Kind::Nothing => "()",
            Kind::Any => "any",
        }
    }
}
