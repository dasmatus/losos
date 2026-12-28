//! Failures as miette diagnostics, in the shape admin-ui/tui uses:
//! one actionable sentence, a stable code, sometimes a hint. The
//! exit status is 1 for every failure here (2 is clap's, for a
//! malformed command line).

use std::fmt;

use miette::Diagnostic;

#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(code))]
pub(crate) struct Fail {
    message: String,
    code: &'static str,
    help: Option<String>,
}

impl Fail {
    pub(crate) fn new(code: &'static str, message: impl Into<String>) -> Fail {
        Fail {
            message: message.into(),
            code,
            help: None,
        }
    }

    pub(crate) fn help(mut self, help: impl Into<String>) -> Fail {
        self.help = Some(help.into());
        self
    }

    pub(crate) fn not_a_repo() -> Fail {
        Fail::new("speedrun::not-a-repo", "not inside a speedrun repository")
            .help("run `speedrun init` here or in a parent directory")
    }
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Fail {}

impl Diagnostic for Fail {
    fn code<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        Some(Box::new(self.code))
    }

    fn help<'a>(&'a self) -> Option<Box<dyn fmt::Display + 'a>> {
        self.help
            .as_deref()
            .map(|h| Box::new(h) as Box<dyn fmt::Display>)
    }
}

pub(crate) type Result<T> = std::result::Result<T, Fail>;

/// The part of speedrun a failure comes from, named by its code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Area {
    Mirror,
    Http,
}

impl Area {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Area::Mirror => "speedrun::mirror",
            Area::Http => "speedrun::http",
        }
    }

    pub(crate) fn fail(self, message: impl Into<String>) -> Fail {
        Fail::new(self.code(), message)
    }
}

impl From<std::io::Error> for Fail {
    fn from(e: std::io::Error) -> Fail {
        Fail::new("speedrun::io", format!("{e}"))
    }
}

impl From<speedrun_core::Error> for Fail {
    fn from(e: speedrun_core::Error) -> Fail {
        Fail::new("speedrun::store", e.to_string())
    }
}
