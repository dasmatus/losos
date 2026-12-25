//! The rules `cargo losos-rules` enforces, by the names the baseline and
//! the report use.

/// One code rule. Old findings of the baselined ones may stay, counted;
/// the rest must hold in every file now.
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
    InlineTest,
    OpenField,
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
    pub(crate) fn all() -> [Rule; 10] {
        [
            Rule::FreeFunction,
            Rule::Constant,
            Rule::LongDocComment,
            Rule::ShortName,
            Rule::AllowAttribute,
            Rule::UnsafeCode,
            Rule::LocalLints,
            Rule::NoStd,
            Rule::InlineTest,
            Rule::OpenField,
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
            Rule::InlineTest => "inline-test",
            Rule::OpenField => "open-field",
        }
    }

    /// Whether old findings of this rule may stay, counted in the baseline.
    pub(crate) fn is_baselined(self) -> bool {
        matches!(
            self,
            Rule::FreeFunction | Rule::Constant | Rule::LongDocComment | Rule::ShortName
        ) || self.is_debt()
    }

    /// Whether the old findings are kept per crate in nix/rule-debt/cargo,
    /// where they may follow code that moves to another file.
    pub(crate) fn is_debt(self) -> bool {
        matches!(self, Rule::InlineTest | Rule::OpenField)
    }

    /// Whether `name` is a rule kept per crate.
    pub(crate) fn names_debt(name: &str) -> bool {
        Rule::all()
            .into_iter()
            .any(|rule| rule.is_debt() && rule.name() == name)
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
            Rule::InlineTest => "tests live in their own files, behind `#[cfg(test)] mod name;`",
            Rule::OpenField => "struct fields are private; other code goes through methods",
        }
    }
}

/// A rule broken once, with what broke it.
#[derive(Clone, Debug, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(what), copy(rule), edit(rule), take(what))]
pub(crate) struct Finding {
    rule: Rule,
    what: String,
}

impl Finding {
    pub(crate) fn new(rule: Rule, what: impl Into<String>) -> Self {
        Finding {
            rule,
            what: what.into(),
        }
    }
}
