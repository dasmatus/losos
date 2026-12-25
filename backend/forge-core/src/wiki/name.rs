//! What a page of a wiki is called: in an address, as a title, as a file.

use crate::access::Refusal;
use alloc::string::{String, ToString};

/// A page's name as an address carries it: `Getting-started`,
/// `guides/Setup`.
pub struct PageName;

impl PageName {
    /// The name an address asks for: parts that are not empty, `.` or `..`,
    /// none starting with a dot, nothing git could read as an option.
    ///
    /// # Errors
    /// That there is no such page.
    pub fn clean(name: &str) -> Result<String, Refusal> {
        let name = name.trim_matches('/');
        let ok = !name.is_empty()
            && name.len() <= 255
            && !name.chars().any(|c| c.is_control() || c == '\\')
            && name
                .split('/')
                .all(|part| !part.is_empty() && !part.starts_with('.') && !part.starts_with('-'));
        if ok {
            Ok(name.to_string())
        } else {
            Err(Refusal::missing("page"))
        }
    }

    /// The name a page gets from its title: spaces to dashes, and nothing a
    /// file name or an address would trip on.
    #[cfg(test)]
    fn from_title(title: &str) -> String {
        let mut out = String::new();
        for c in title.trim().chars() {
            if c.is_whitespace() {
                if !out.ends_with('-') {
                    out.push('-');
                }
            } else if !c.is_control() && !"/\\:*?\"<>|#%".contains(c) {
                out.push(c);
            }
        }
        let out: String = out.chars().take(120).collect();
        out.trim_matches(|c| c == '-' || c == '.').to_string()
    }

    /// "Getting started" from `guides/Getting-started`.
    #[must_use]
    pub fn title(name: &str) -> String {
        Self::last(name).replace('-', " ")
    }

    /// The name of the page the file at `path` is, if it is one.
    #[must_use]
    pub fn of_file(path: &str) -> Option<&str> {
        let ending = if Self::is_md(path) {
            ".md"
        } else if path.to_ascii_lowercase().ends_with(".markdown") {
            ".markdown"
        } else {
            return None;
        };
        let stem = &path[..path.len() - ending.len()];
        (!stem.is_empty() && !stem.split('/').any(|part| part.starts_with('.'))).then_some(stem)
    }

    /// Whether the file is `<something>.md`, whatever its case.
    fn is_md(path: &str) -> bool {
        Self::last(path)
            .rsplit_once('.')
            .is_some_and(|(stem, end)| !stem.is_empty() && end.eq_ignore_ascii_case("md"))
    }

    /// Pages, not the frame: `_Sidebar` and `_Footer` (any `_` name) are
    /// drawn around the pages rather than listed among them.
    #[must_use]
    pub fn is_listed(name: &str) -> bool {
        !Self::last(name).starts_with('_')
    }

    fn last(name: &str) -> &str {
        name.rsplit('/').next().unwrap_or(name)
    }
}

#[cfg(test)]
mod tests;
