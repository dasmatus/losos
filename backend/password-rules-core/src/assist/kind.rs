//! What a value is, and what a word is for.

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

/// What a word is for, which picks its icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Keyword,
    /// A name the box gives a script, such as `password`.
    Given,
    /// A name the script gives itself.
    Own,
    Method,
    Function,
    /// `true` and `false`.
    Value,
}

impl Sort {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Sort::Keyword => "keyword",
            Sort::Given => "constant",
            Sort::Own => "variable",
            Sort::Method => "method",
            Sort::Function => "function",
            Sort::Value => "value",
        }
    }
}
