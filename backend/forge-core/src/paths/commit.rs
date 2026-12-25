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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_is_whole_and_hex() {
        assert!(CommitId::is_sha1(CommitId::none()));
        assert!(CommitId::is_sha1(&"Ab".repeat(20)));
        assert!(!CommitId::is_sha1(&"ab".repeat(32)));
        assert!(CommitId::is_full(&"ab".repeat(32)));
        assert!(!CommitId::is_full("abc123"));
        assert!(!CommitId::is_full(&"zz".repeat(20)));
    }
}
