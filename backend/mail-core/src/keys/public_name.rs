//! Which domains the box may ask over the internet.

/// A name that means the same thing everywhere.
pub struct PublicName;

impl PublicName {
    /// Whether `domain` is a dotted name of letters, digits and hyphens,
    /// not an address, not a name that only means something on this
    /// network.
    #[must_use]
    pub fn is(domain: &str) -> bool {
        let d = domain.trim_end_matches('.').to_ascii_lowercase();
        d.contains('.')
            && d.len() <= 253
            && d.split('.').all(|label| {
                !label.is_empty()
                    && label.len() <= 63
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            })
            && !d.split('.').all(|l| l.chars().all(|c| c.is_ascii_digit()))
            && ![".local", ".home.arpa", ".internal", ".localhost", ".lan"]
                .iter()
                .any(|s| d.ends_with(s))
            && d != "localhost"
    }
}
