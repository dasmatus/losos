//! The values whose wrong shape would leave the box out of reach.

/// `losos.hostName`.
pub struct HostName;

impl HostName {
    /// Whether `name` is one DNS label by RFC 1123: 1 to 63 characters,
    /// alphanumeric at both ends, hyphens between. It becomes the mDNS name
    /// the box is reached by, and nobody can log in to repair a bad one.
    #[must_use]
    pub fn is_valid(name: &str) -> bool {
        let bytes = name.as_bytes();
        let ends = |byte: Option<&u8>| byte.is_some_and(u8::is_ascii_alphanumeric);
        bytes.len() <= 63
            && ends(bytes.first())
            && ends(bytes.last())
            && bytes
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
    }
}

/// `losos.cluster.computeWindow.{start,end}`.
pub struct TimeOfDay;

impl TimeOfDay {
    /// Whether `text` is a time spelled exactly `HH:MM`, 00:00 to 23:59, as
    /// `<input type="time">` writes it. The edge labels this box by it, and
    /// any other spelling gives a window that never opens.
    #[must_use]
    pub fn is_valid(text: &str) -> bool {
        let [h1, h2, b':', m1, m2] = text.as_bytes() else {
            return false;
        };
        [h1, h2, m1, m2].iter().all(|b| b.is_ascii_digit())
            && (h1 - b'0') * 10 + (h2 - b'0') < 24
            && (m1 - b'0') * 10 + (m2 - b'0') < 60
    }
}

/// A value as the file spells it.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(super) struct Raw<'a>(&'a str);

impl<'a> Raw<'a> {
    /// The value without one matching pair of surrounding double quotes.
    pub(super) fn unquoted(&self) -> &'a str {
        self.0
            .strip_prefix('"')
            .and_then(|rest| rest.strip_suffix('"'))
            .unwrap_or(self.0)
    }
}
