//! `losos-hivemind ask`: one line to the service, its words back.

use alloc::{format, string::String, vec::Vec};
use losos_plugin::exec;

/// The service, reached through its own program.
pub struct Service;

/// Why a question got no `ok`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The service is not running, or not on this box.
    Down,
    /// It answered `error` with this reason.
    Said(String),
}

impl Refused {
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Self::Down => 503,
            Self::Said(_) => 409,
        }
    }

    #[must_use]
    pub fn message(&self) -> &str {
        match self {
            Self::Down => "hivemind is not running on this box",
            Self::Said(why) => why,
        }
    }
}

impl Service {
    /// The program that asks `words`. They go to it on stdin and never as
    /// arguments, which any process on the box can read: one may be a
    /// pairing code.
    #[must_use]
    pub fn command(words: &[&str]) -> exec::Command {
        exec::Command::new("losos-hivemind")
            .args(["ask", "-"])
            .stdin(format!("{}\n", words.join("\t")).into_bytes())
            .timeout_ms(40_000)
    }

    /// The answer's words after `ok`.
    ///
    /// # Errors
    /// [`Refused`] when the program fails or the service says `error`.
    pub fn ask(words: &[&str]) -> Result<Vec<String>, Refused> {
        let out = Self::command(words).output().map_err(|_| Refused::Down)?;
        Self::words(out.status, &out.stdout_string())
    }

    /// Read `ask`'s exit status and line: 0 with `ok`, 1 with `error`.
    ///
    /// # Errors
    /// [`Refused`] for anything but `ok`.
    pub fn words(status: i32, line: &str) -> Result<Vec<String>, Refused> {
        let mut words = line.trim_end_matches('\n').split('\t').map(String::from);
        match (status, words.next().as_deref()) {
            (0, Some("ok")) => Ok(words.filter(|w| !w.is_empty()).collect()),
            (1, Some("error")) => Err(Refused::Said(words.collect::<Vec<_>>().join(" "))),
            _ => Err(Refused::Down),
        }
    }
}
