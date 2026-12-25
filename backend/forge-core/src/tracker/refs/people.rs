//! `@eva`: the people a text mentions.

use super::Prose;
use crate::Names;
use alloc::string::String;
use alloc::vec::Vec;

/// The people a text speaks to.
pub struct People;

impl People {
    /// The people `text` mentions: `@eva`, lower case, once each.
    #[must_use]
    pub fn mentioned(text: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for line in Prose::lines(text) {
            for (i, _) in line.match_indices('@') {
                // `me@example.org` is an address, not a mention.
                if line[..i]
                    .chars()
                    .last()
                    .is_some_and(|c| c.is_alphanumeric() || c == '.' || c == '_')
                {
                    continue;
                }
                let rest = &line[i + 1..];
                let end = rest
                    .find(|c: char| {
                        !(c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
                    })
                    .unwrap_or(rest.len());
                let login = rest[..end].trim_end_matches('.').to_ascii_lowercase();
                if !login.is_empty() && Names::owner(&login).is_ok() && !out.contains(&login) {
                    out.push(login);
                }
            }
        }
        out
    }
}
