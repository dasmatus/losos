//! `hashFiles`: which files its patterns take.

use crate::glob::Glob;
use alloc::string::String;

/// The patterns of one call; one that starts with `!` leaves files out.
#[derive(Clone, Copy)]
pub struct HashPatterns<'a>(pub &'a [String]);

impl HashPatterns<'_> {
    /// Whether they take `path`, relative to the workspace.
    #[must_use]
    pub fn take(self, path: &str) -> bool {
        let hits = |pattern: &str| Glob::matches(pattern.trim_start_matches("./"), path);
        let mut taken = false;
        for pattern in self.0 {
            match pattern.strip_prefix('!') {
                Some(out) if hits(out) => return false,
                Some(_) => {}
                None => taken = taken || hits(pattern),
            }
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::HashPatterns;

    #[test]
    fn an_exclusion_wins_wherever_it_stands() {
        let patterns = ["!./vendor/**".into(), "**/Cargo.lock".into()];
        let patterns = HashPatterns(&patterns);
        assert!(patterns.take("a/Cargo.lock"));
        assert!(!patterns.take("vendor/a/Cargo.lock"));
        assert!(!patterns.take("a/Cargo.toml"));
        assert!(!HashPatterns(&[]).take("a"));
    }
}
