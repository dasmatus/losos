//! The files of the file commands.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// A `$GITHUB_ENV` or `$GITHUB_OUTPUT` file: `name=value` lines, or
/// `name<<DELIMITER` followed by lines up to the delimiter.
pub struct Pairs;

impl Pairs {
    /// # Errors
    /// When a line is neither form, or a delimiter never comes.
    pub fn parse(text: &str) -> Result<Vec<(String, String)>, String> {
        let mut out = Vec::new();
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if line.trim().is_empty() {
                continue;
            }
            let heredoc = line.split_once("<<");
            let equals = line.split_once('=');
            let use_heredoc = match (heredoc, equals) {
                (Some((before, _)), Some((name, _))) => before.len() < name.len(),
                (Some(_), None) => true,
                _ => false,
            };
            if use_heredoc {
                let (name, delimiter) = heredoc.unwrap_or_default();
                let value = Self::until(&mut lines, delimiter)
                    .ok_or_else(|| format!("{name}: the delimiter {delimiter} never came"))?;
                out.push((name.to_string(), value));
            } else if let Some((name, value)) = equals {
                out.push((name.to_string(), value.to_string()));
            } else {
                return Err(format!("not name=value or name<<DELIMITER: {line}"));
            }
        }
        Ok(out)
    }

    /// The lines up to `delimiter`, which must come.
    fn until(lines: &mut core::str::Lines<'_>, delimiter: &str) -> Option<String> {
        let mut value = Vec::new();
        loop {
            let line = lines.next()?;
            if line == delimiter {
                return Some(value.join("\n"));
            }
            value.push(line);
        }
    }

    /// Whether `$GITHUB_ENV` may set `name`: no step makes the node of a
    /// later action load code of its own.
    #[must_use]
    pub fn may_set(name: &str, value: &str) -> bool {
        !(name == "NODE_OPTIONS" && value.contains("--require"))
    }

    /// The entries of a `$GITHUB_PATH` file, in its order.
    pub fn path_entries(text: &str) -> impl Iterator<Item = &str> {
        text.lines()
            .map(str::trim)
            .filter(|entry| !entry.is_empty())
    }
}
