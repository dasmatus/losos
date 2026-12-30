//! Secrets a request presents.

/// Reads and compares them.
#[derive(Debug, Clone, Copy)]
pub struct Secret;

impl Secret {
    /// Compare two secrets without an early exit on the first differing byte.
    // The length check does short-circuit, which leaks only the length of
    // what was presented: the token's own length is fixed and public.
    #[must_use]
    pub fn same(left: &str, right: &str) -> bool {
        left.len() == right.len()
            && left
                .bytes()
                .zip(right.bytes())
                .fold(0u8, |acc, (one, other)| acc | (one ^ other))
                == 0
    }

    /// Whether `presented` is the secret a file holds, which may end in a
    /// newline. An empty file is nobody's secret.
    #[must_use]
    pub fn is_kept(presented: &str, file: &str) -> bool {
        let kept = file.trim();
        !kept.is_empty() && Self::same(presented, kept)
    }

    /// The credentials out of an `Authorization: Bearer <token>` header.
    // RFC 7235 makes the scheme case-insensitive.
    #[must_use]
    pub fn bearer(header: &str) -> Option<&str> {
        let (scheme, credentials) = header.split_once(' ')?;
        scheme
            .eq_ignore_ascii_case("bearer")
            .then(|| credentials.trim_start_matches(' '))
    }
}
