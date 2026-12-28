//! The names boxes, people on them and shares go by.

use alloc::string::String;

/// `bob@box.example`: a person and the box they are on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Address;

impl Address {
    /// A box name as other boxes reach it: a DNS name, lower case, no port,
    /// no path. `bob@box.example` addresses use the part after the `@`.
    #[must_use]
    pub fn valid_box_name(name: &str) -> bool {
        !name.is_empty()
            && name.len() <= 253
            && !name.starts_with('.')
            && !name.ends_with('.')
            && !name.contains("..")
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
    }

    /// Split `bob@box.example` into its login and box name.
    #[must_use]
    pub fn split(address: &str) -> Option<(&str, &str)> {
        let (login, host) = address.rsplit_once('@')?;
        let ok_login = !login.is_empty()
            && login.len() <= 64
            && login
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
        (ok_login && Self::valid_box_name(host)).then_some((login, host))
    }
}

/// A share's id: letters and digits, because it goes into file names and
/// URLs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShareId;

impl ShareId {
    /// An id from random bytes, without the letters that look alike.
    #[must_use]
    pub fn from_random(bytes: &[u8]) -> String {
        let alphabet = b"abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
        bytes
            .iter()
            .map(|b| char::from(alphabet[usize::from(*b) % alphabet.len()]))
            .collect()
    }
}
