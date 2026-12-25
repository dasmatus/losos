//! Why a rebuild failed, found in what it printed.

use alloc::string::String;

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
        self.last(Self::names_units)
            .or_else(|| self.last(Self::is_error))
            .or_else(|| self.last(|line| !Self::is_epilogue(line)))
            .or_else(|| self.last(|_| true))
            .unwrap_or_default()
    }

    /// The last line that says something and that `keep` keeps, trimmed.
    fn last(&self, keep: fn(&str) -> bool) -> Option<&'a str> {
        self.0
            .iter()
            .map(|line| line.trim())
            .rfind(|line| !line.is_empty() && keep(line))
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
