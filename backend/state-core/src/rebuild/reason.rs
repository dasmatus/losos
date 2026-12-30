//! Why a rebuild failed, found in what it printed.

use alloc::format;
use alloc::string::{String, ToString};

/// The end of a failed rebuild's output, oldest line first.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Reason<'a>(&'a [String]);

impl<'a> Reason<'a> {
    /// The line naming the units that did not start, else the last `error:`
    /// line that says something, else the last line that is not
    /// `nixos-rebuild` naming the command that failed, else the last; empty
    /// when nothing was printed.
    #[must_use]
    pub fn line(&self) -> &'a str {
        self.told_at().map_or("", |at| self.0[at].trim())
    }

    /// [`Reason::line`] and the place Nix names right under it: without the
    /// file, "syntax error, unexpected end of file" tells nobody what to fix.
    #[must_use]
    pub fn sentence(&self) -> String {
        let below = self.told_at().and_then(|at| self.0.get(at + 1));
        let place = below
            .map(|line| line.trim())
            .filter(|line| line.starts_with("at "));
        match place {
            Some(place) => format!("{} {}", self.line(), place.trim_end_matches(':')),
            None => self.line().to_string(),
        }
    }

    /// Where [`Reason::line`] stands.
    fn told_at(&self) -> Option<usize> {
        self.last(Self::names_units)
            .or_else(|| self.last(Self::is_error))
            .or_else(|| self.last(|line| !Self::is_epilogue(line)))
            .or_else(|| self.last(|_| true))
    }

    /// The last line that says something and that `keep` keeps.
    fn last(&self, keep: fn(&str) -> bool) -> Option<usize> {
        self.0
            .iter()
            .map(|line| line.trim())
            .rposition(|line| !line.is_empty() && keep(line))
    }

    /// The switch prints this, then the whole `systemctl status` of each
    /// unit, whose last line is often no more than `CPU: 56.469s`.
    fn names_units(line: &str) -> bool {
        line.starts_with("warning: the following units failed: ")
    }

    /// Nix opens a trace with a bare `error:` and ends it with the real one.
    fn is_error(line: &str) -> bool {
        line.strip_prefix("error:")
            .is_some_and(|said| !said.trim().is_empty())
    }

    /// `Command 'nix … build …' returned non-zero exit status 1.`
    fn is_epilogue(line: &str) -> bool {
        line.starts_with("Command '") && line.contains("returned non-zero exit status")
    }
}
