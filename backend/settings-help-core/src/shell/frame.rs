//! What a command is inside of at some place.

use core::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// Double quotes, in which `$` still counts.
    Quotes,
    /// `( … )`
    Shell,
    /// `$( … )`
    Output,
    /// `` ` … ` ``
    Ticks,
    /// `${ … }`
    Value,
    /// `{ …; }`
    Group,
    If,
    /// `for`, `while`, `until` or `select`
    Loop,
    Case,
}

impl Kind {
    /// The word or sign that ends it.
    pub(super) fn end(self) -> &'static str {
        match self {
            Kind::Quotes => "\"",
            Kind::Shell | Kind::Output => ")",
            Kind::Ticks => "`",
            Kind::Value | Kind::Group => "}",
            Kind::If => "fi",
            Kind::Loop => "done",
            Kind::Case => "esac",
        }
    }

    /// The word its commands start after.
    pub(super) fn middle(self) -> Option<&'static str> {
        match self {
            Kind::If => Some("then"),
            Kind::Loop => Some("do"),
            Kind::Case => Some("in"),
            _ => None,
        }
    }

    /// What a word opens where a command can start.
    pub(super) fn opened(word: &str) -> Option<Kind> {
        match word {
            "if" => Some(Kind::If),
            "for" | "while" | "until" | "select" => Some(Kind::Loop),
            "case" => Some(Kind::Case),
            "{" => Some(Kind::Group),
            _ => None,
        }
    }

    pub(super) fn closed(word: &str) -> Option<Kind> {
        match word {
            "fi" => Some(Kind::If),
            "done" => Some(Kind::Loop),
            "esac" => Some(Kind::Case),
            "}" => Some(Kind::Group),
            _ => None,
        }
    }
}

/// Something open, and where it was opened.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(range), copy(kind, begun), set(begun), build)]
pub(super) struct Frame {
    kind: Kind,
    range: Range<usize>,
    /// Its `then`, `do` or `in` was read.
    begun: bool,
}
