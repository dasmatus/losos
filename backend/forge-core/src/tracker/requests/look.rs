//! The name and colour of a state, a label, a view or a project.

use crate::access::Refusal;
use alloc::format;
use alloc::string::{String, ToString};

pub(super) struct Look;

impl Look {
    /// The name, trimmed, of a `what`; `None` when none was sent.
    pub(super) fn name(name: Option<&str>, what: &str) -> Result<Option<String>, Refusal> {
        match name {
            None => Ok(None),
            Some(name) if name.trim().is_empty() || name.chars().count() > 40 => Err(Refusal::bad(
                format!("A {what} name is 1 to 40 characters."),
            )),
            Some(name) => Ok(Some(name.trim().to_string())),
        }
    }

    /// A colour is `#rrggbb`, or empty for none.
    pub(super) fn check_color(color: Option<&str>) -> Result<(), Refusal> {
        let good = |color: &str| {
            color.is_empty()
                || (color.len() == 7
                    && color.starts_with('#')
                    && color[1..].chars().all(|digit| digit.is_ascii_hexdigit()))
        };
        if color.is_none_or(good) {
            Ok(())
        } else {
            Err(Refusal::bad("A colour is #rrggbb."))
        }
    }
}

#[cfg(test)]
mod tests;
