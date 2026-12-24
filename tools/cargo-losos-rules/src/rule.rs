//! The rules `cargo losos-rules` enforces, by the names the baseline and
//! the report use.

/// One code rule. The first four are ratcheted by the baseline; the rest
/// must hold in every file now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Rule {
    FreeFunction,
    Constant,
    LongDocComment,
    ShortName,
    AllowAttribute,
    UnsafeCode,
    LocalLints,
    NoStd,
}

/// The numbers the rules are written in.
pub(crate) enum Limit {
    DocCommentLines = 5,
}

impl Limit {
    pub(crate) fn value(self) -> usize {
        self as usize
    }
}

impl Rule {
    pub(crate) fn all() -> [Rule; 8] {
        [
            Rule::FreeFunction,
            Rule::Constant,
            Rule::LongDocComment,
            Rule::ShortName,
            Rule::AllowAttribute,
            Rule::UnsafeCode,
            Rule::LocalLints,
            Rule::NoStd,
        ]
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Rule::FreeFunction => "free-function",
            Rule::Constant => "constant",
            Rule::LongDocComment => "long-doc-comment",
            Rule::ShortName => "short-name",
            Rule::AllowAttribute => "allow-attribute",
            Rule::UnsafeCode => "unsafe-code",
            Rule::LocalLints => "local-lints",
            Rule::NoStd => "no-std",
        }
    }

    /// Whether old findings of this rule may stay, counted in the baseline.
    pub(crate) fn is_baselined(self) -> bool {
        matches!(
            self,
            Rule::FreeFunction | Rule::Constant | Rule::LongDocComment | Rule::ShortName
        )
    }

    pub(crate) fn explain(self) -> &'static str {
        match self {
            Rule::FreeFunction => "every function is a method (main and tests aside)",
            Rule::Constant => "no const or static items; use an enum",
            Rule::LongDocComment => "a doc comment is at most five lines",
            Rule::ShortName => "no one-letter names for functions, types, fields, parameters",
            Rule::AllowAttribute => "no allow or expect attribute; fix the warning",
            Rule::UnsafeCode => "no unsafe code",
            Rule::LocalLints => {
                "the crate takes `[lints] workspace = true` and no lint table of its own"
            }
            Rule::NoStd => "a crate is no_std, or its Cargo.toml says why it needs std",
        }
    }
}

/// A rule broken once, with what broke it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    pub(crate) rule: Rule,
    pub(crate) what: String,
}

impl Finding {
    pub(crate) fn new(rule: Rule, what: impl Into<String>) -> Self {
        Finding {
            rule,
            what: what.into(),
        }
    }
}
