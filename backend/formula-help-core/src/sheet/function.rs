//! The functions a formula may call, as `losos-sheets-core` knows them.

use alloc::{format, string::String};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Function {
    Sum,
    Avg,
    Min,
    Max,
    Count,
    If,
    Round,
    Abs,
    Power,
    Coalesce,
    Len,
    Upper,
    Lower,
}

impl Function {
    /// The ones asked for most come first.
    pub(crate) fn all() -> [Function; 13] {
        [
            Function::Sum,
            Function::Avg,
            Function::Min,
            Function::Max,
            Function::Count,
            Function::If,
            Function::Round,
            Function::Abs,
            Function::Power,
            Function::Coalesce,
            Function::Len,
            Function::Upper,
            Function::Lower,
        ]
    }

    /// The names it goes by; the first one is offered.
    fn names(self) -> &'static [&'static str] {
        match self {
            Function::Sum => &["SUM"],
            Function::Avg => &["AVERAGE", "AVG"],
            Function::Min => &["MIN"],
            Function::Max => &["MAX"],
            Function::Count => &["COUNT"],
            Function::If => &["IF"],
            Function::Round => &["ROUND"],
            Function::Abs => &["ABS"],
            Function::Power => &["POWER"],
            Function::Coalesce => &["COALESCE"],
            Function::Len => &["LEN", "LENGTH"],
            Function::Upper => &["UPPER"],
            Function::Lower => &["LOWER"],
        }
    }

    pub(crate) fn name(self) -> &'static str {
        self.names()[0]
    }

    pub(crate) fn named(name: &str) -> Option<Function> {
        let goes_by = |function: &Function| {
            let names = function.names().iter();
            names.clone().any(|one| one.eq_ignore_ascii_case(name))
        };
        Function::all().into_iter().find(goes_by)
    }

    /// What stands between its brackets.
    pub(crate) fn takes(self) -> &'static [&'static str] {
        match self {
            Function::Sum | Function::Avg | Function::Min | Function::Max | Function::Count => {
                &["cells"]
            }
            Function::If => &["test", "yes", "no"],
            Function::Round => &["number", "digits"],
            Function::Abs => &["number"],
            Function::Power => &["number", "power"],
            Function::Coalesce => &["value", "other", "..."],
            Function::Len | Function::Upper | Function::Lower => &["text"],
        }
    }

    pub(crate) fn gives(self) -> &'static str {
        match self {
            Function::If | Function::Coalesce => "value",
            Function::Upper | Function::Lower => "text",
            _ => "number",
        }
    }

    /// The fewest and the most arguments.
    pub(crate) fn count(self) -> (usize, usize) {
        match self {
            Function::Coalesce => (2, 8),
            _ => (self.takes().len(), self.takes().len()),
        }
    }

    /// Whether it takes a range such as `A2:A9`.
    pub(crate) fn takes_range(self) -> bool {
        matches!(
            self,
            Function::Sum | Function::Avg | Function::Min | Function::Max | Function::Count
        )
    }

    pub(crate) fn shape(self) -> String {
        format!("{}({})", self.name(), self.takes().join(", "))
    }

    /// The key of its description.
    pub(crate) fn about(self) -> String {
        format!("formulaHelp.sheet.{}", self.name())
    }
}
