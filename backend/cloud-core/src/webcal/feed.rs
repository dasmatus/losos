//! A feed's address.

use alloc::borrow::ToOwned;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};

/// The bounds of one read.
#[derive(Debug, Clone, Copy)]
pub enum Limit {
    /// The largest feed read, in bytes.
    Bytes = 10 * 1024 * 1024,
    /// How long one read may take, in seconds.
    Seconds = 30,
    /// The longest feed address kept.
    Url = 2048,
}

impl Limit {
    #[must_use]
    pub const fn value(self) -> usize {
        self as usize
    }
}

/// A feed address.
pub struct Feed;

impl Feed {
    /// A feed address as it is kept: `webcal://` and `webcals://` as given,
    /// http and https otherwise, no user name or password in it, no spaces.
    ///
    /// # Errors
    /// Why the address is not kept, in words.
    pub fn normalize(raw: &str) -> Result<String, String> {
        let raw = raw.trim();
        if raw.len() > Limit::Url.value() {
            return Err("the address is too long".into());
        }
        let lower = raw.to_ascii_lowercase();
        let rest = ["webcal://", "webcals://", "https://", "http://"]
            .iter()
            .find_map(|scheme| lower.starts_with(scheme).then(|| &raw[scheme.len()..]))
            .ok_or("a calendar address starts with webcal://, https:// or http://")?;
        let scheme = &lower[..lower.len() - rest.len()];
        let parsed = url::Url::parse(&format!("https://{rest}"))
            .map_err(|_| "that is not a web address".to_string())?;
        if !parsed.username().is_empty() || parsed.password().is_some() {
            return Err("put no user name or password in the address".into());
        }
        if parsed.host_str().is_none_or(str::is_empty) {
            return Err("the address names no server".into());
        }
        let tail = &parsed.as_str()["https://".len()..];
        Ok(format!("{scheme}{tail}"))
    }

    /// The addresses a feed address is tried at, in order. `webcal://` is
    /// https first and plain http when nothing answers on https, which is
    /// what the scheme has always meant.
    #[must_use]
    pub fn attempts(address: &str) -> Vec<String> {
        let lower = address.to_ascii_lowercase();
        if lower.starts_with("webcal://") {
            let rest = &address["webcal://".len()..];
            vec![format!("https://{rest}"), format!("http://{rest}")]
        } else if lower.starts_with("webcals://") {
            vec![format!("https://{}", &address["webcals://".len()..])]
        } else {
            vec![address.to_owned()]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_kept_as_given_without_secrets() {
        assert_eq!(
            Feed::normalize(" webcal://feeds.example/tax.ics ").unwrap(),
            "webcal://feeds.example/tax.ics"
        );
        assert_eq!(
            Feed::normalize("https://x.edupage.org/timetable/ics?id=1&k=a b").unwrap(),
            "https://x.edupage.org/timetable/ics?id=1&k=a%20b"
        );
        assert!(Feed::normalize("ftp://feeds.example/a.ics").is_err());
        assert!(Feed::normalize("file:///etc/passwd").is_err());
        assert!(Feed::normalize("https://me:secret@feeds.example/a.ics").is_err());
        assert!(Feed::normalize("https://").is_err());
        assert_eq!(
            Feed::attempts("webcal://feeds.example/a.ics"),
            ["https://feeds.example/a.ics", "http://feeds.example/a.ics"]
        );
        assert_eq!(
            Feed::attempts("webcals://f.example/a"),
            ["https://f.example/a"]
        );
        assert_eq!(Feed::attempts("http://f.example/a"), ["http://f.example/a"]);
    }
}
