//! The scopes an access token carries.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// A token's scopes: `read:<family>`, `write:<family>` or `all`.
pub struct Scopes;

impl Scopes {
    /// The families a scope can name.
    #[must_use]
    pub fn families() -> [&'static str; 4] {
        ["repository", "user", "issue", "admin"]
    }

    /// Whether `scopes` grant `family` (writing implies reading).
    #[must_use]
    pub fn allow(scopes: &[String], family: &str, write: bool) -> bool {
        scopes.iter().any(|scope| {
            scope == "all"
                || *scope == format!("write:{family}")
                || (!write && *scope == format!("read:{family}"))
        })
    }

    /// A scope list as a person asked for it, checked, in order and each
    /// scope once.
    ///
    /// # Errors
    /// Which scope is none, or that there is none at all.
    pub fn checked(scopes: &[String]) -> Result<Vec<String>, String> {
        if scopes.is_empty() {
            return Err("a token needs at least one scope".to_string());
        }
        for scope in scopes {
            let ok = scope == "all"
                || scope.split_once(':').is_some_and(|(level, family)| {
                    matches!(level, "read" | "write") && Self::families().contains(&family)
                });
            if !ok {
                return Err(format!("\"{scope}\" is not a scope"));
            }
        }
        let mut out = scopes.to_vec();
        out.sort();
        out.dedup();
        Ok(out)
    }

    /// What a token for a person from another box may do: read, take part
    /// in issues and pull requests, and push to their own branches
    /// ([`super::Caller::own_branches`]).
    #[must_use]
    pub fn of_a_guest() -> Vec<String> {
        ["write:issue", "write:repository", "read:user"]
            .map(String::from)
            .to_vec()
    }
}

#[cfg(test)]
mod tests;
