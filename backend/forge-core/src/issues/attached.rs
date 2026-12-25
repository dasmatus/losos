//! A file attached to an issue: its id, and the header it is sent with.

use alloc::format;
use alloc::string::String;

pub struct Attached;

impl Attached {
    /// Whether `uuid` can be one, checked before it is part of a path.
    #[must_use]
    pub fn is_id(uuid: &str) -> bool {
        !uuid.is_empty()
            && uuid
                .chars()
                .all(|letter| letter.is_ascii_hexdigit() || letter == '-')
    }

    /// The `Content-Disposition` that saves it under its own name.
    #[must_use]
    pub fn disposition(name: &str) -> String {
        let name = name.replace(['"', '\\', '\r', '\n'], "_");
        format!("attachment; filename=\"{name}\"")
    }
}

#[cfg(test)]
mod tests;
