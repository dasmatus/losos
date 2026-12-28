//! One command the installer runs: the line `script` gets, and the words for
//! a failure.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Display;

/// A program and its arguments.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct CommandLine<'text> {
    /// The program.
    exe: &'text str,
    /// Its arguments.
    args: &'text [&'text str],
}

impl CommandLine<'_> {
    /// One argument, quoted for the shell.
    fn quote(value: &str) -> String {
        format!("'{}'", value.replace('\'', "'\\''"))
    }

    /// Every word, the program first.
    fn words(&self) -> impl Iterator<Item = &str> {
        core::iter::once(self.exe).chain(self.args.iter().copied())
    }

    /// The line for the shell util-linux `script` starts, every word quoted.
    #[must_use]
    pub fn quoted(&self) -> String {
        self.words().map(Self::quote).collect::<Vec<_>>().join(" ")
    }

    /// The words for a live command that failed: its output is on tty2, which
    /// `hint` points to.
    #[must_use]
    pub fn failed_live(&self, status: impl Display, hint: &str) -> String {
        let line = self.words().collect::<Vec<_>>().join(" ");
        format!("{line} failed ({status}); {hint}")
    }

    /// The words for a quiet command that failed, with what it said.
    #[must_use]
    pub fn failed_quiet(&self, status: impl Display, stderr: &str) -> String {
        format!(
            "{} {} failed ({status}):\n{stderr}",
            self.exe,
            self.args.join(" ")
        )
    }
}

#[cfg(test)]
mod tests;
