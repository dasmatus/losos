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

    /// The `Content-Disposition` that saves it under its own name. A name
    /// with letters outside ASCII goes a second time, encoded (RFC 6266).
    #[must_use]
    pub fn disposition(name: &str) -> String {
        let plain: String = name
            .chars()
            .map(|letter| match letter {
                '"' | '\\' => '_',
                ' '..='~' => letter,
                _ => '_',
            })
            .collect();
        if name.is_ascii() {
            return format!("attachment; filename=\"{plain}\"");
        }
        let encoded = Self::encoded(name);
        format!("attachment; filename=\"{plain}\"; filename*=UTF-8''{encoded}")
    }

    fn encoded(name: &str) -> String {
        name.bytes()
            .map(|byte| match byte {
                b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' | b'-' | b'.' | b'_' => {
                    String::from(char::from(byte))
                }
                _ => format!("%{byte:02X}"),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
