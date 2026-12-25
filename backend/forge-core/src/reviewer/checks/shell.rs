//! Variables a shell command gets without quotes.

use alloc::format;
use alloc::vec::Vec;

use super::{Code, Lead, ShellWords};

/// The check for unquoted variables.
pub(super) struct Shell;

impl Shell {
    /// A command that changes or removes files given a variable outside double
    /// quotes: a space in it makes two arguments, an empty one a different
    /// command.
    pub(super) fn check(number: u32, text: &str) -> Option<Lead> {
        let code = Code::part(text, "Shell");
        let trimmed = code.trim_start();
        let body = trimmed.strip_prefix("RUN ").unwrap_or(trimmed);
        let mut words = body.split_whitespace();
        let mut command = words.next()?;
        if command == "sudo" {
            command = words.next()?;
        }
        if !["rm", "mv", "cp", "chmod", "chown", "rmdir", "ln", "rsync"].contains(&command) {
            return None;
        }
        let names = ShellWords::unquoted_variables(body);
        if names.is_empty() {
            return None;
        }
        let list = names
            .iter()
            .map(|v| format!("`${v}`"))
            .collect::<Vec<_>>()
            .join(", ");
        let mut found = Lead::new(
            number,
            "shell-quotes",
            format!(
                "`{command}` gets {list} without double quotes. A space in the value splits it into two paths, and an empty value leaves the command working on the wrong place. Put each variable in double quotes."
            ),
        );
        found.suggestion = Some(ShellWords::quote_variables(code));
        Some(found)
    }
}
