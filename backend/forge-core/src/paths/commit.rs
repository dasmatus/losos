//! Commit ids.

/// A commit's id as git writes one.
pub struct CommitId;

impl CommitId {
    /// The all-zero id git uses for "no commit".
    #[must_use]
    pub fn none() -> &'static str {
        "0000000000000000000000000000000000000000"
    }

    fn is_hex(text: &str) -> bool {
        text.chars().all(|c| c.is_ascii_hexdigit())
    }

    /// Whether `text` is a full SHA-1 id, which statuses are kept under.
    #[must_use]
    pub fn is_sha1(text: &str) -> bool {
        text.len() == 40 && Self::is_hex(text)
    }

    /// Whether `text` is a full id of either length, SHA-1 or SHA-256.
    #[must_use]
    pub fn is_full(text: &str) -> bool {
        (text.len() == 40 || text.len() == 64) && Self::is_hex(text)
    }

    /// Whether `text` can be the start of an id, as git shortens one, or a
    /// whole one.
    #[must_use]
    pub fn is_start(text: &str) -> bool {
        (7..=64).contains(&text.len()) && Self::is_hex(text)
    }
}

#[cfg(test)]
mod tests;
