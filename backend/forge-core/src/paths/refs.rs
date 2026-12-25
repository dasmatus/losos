//! Refs a request or a push names.

use super::CommitId;
use crate::records::{Permission, Repo};
use crate::Names;
use alloc::format;
use alloc::string::{String, ToString};
use serde_json::{json, Value};

/// Checks and choices about ref names.
pub struct RefName;

impl RefName {
    /// Whether a page may ask for `rev`: a full commit id, or a name a
    /// branch can have.
    #[must_use]
    pub fn is_askable(rev: &str) -> bool {
        CommitId::is_full(rev) || Names::branch(rev).is_ok()
    }

    /// The full ref `asked` means: the default branch when it is empty, a
    /// branch unless it says `refs/` itself.
    #[must_use]
    pub fn wanted(asked: &str, default_branch: &str) -> String {
        match asked.trim() {
            "" => format!("refs/heads/{default_branch}"),
            full if full.starts_with("refs/") => full.to_string(),
            branch => format!("refs/heads/{branch}"),
        }
    }

    /// A ref, never an option or a revision expression.
    #[must_use]
    pub fn is_plain(name: &str) -> bool {
        name.chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c))
            && !name.contains("..")
    }

    /// The branch to make the default after a push, from the refs there are
    /// now: the first one, when the default branch is not there.
    #[must_use]
    pub fn new_default(refs: &[&str], default_branch: &str) -> Option<String> {
        let default = format!("refs/heads/{default_branch}");
        if refs.contains(&default.as_str()) {
            return None;
        }
        refs.iter()
            .find(|name| name.starts_with("refs/heads/"))
            .map(|name| name.trim_start_matches("refs/heads/").to_string())
    }
}

impl Repo {
    /// What a service on the box is told about the repository: what the
    /// person it asked for may do, and the commit `wanted` is on, if any.
    #[must_use]
    pub fn info(&self, permission: Permission, wanted: &str, sha: Option<&str>) -> Value {
        json!({
            "owner": self.owner,
            "name": self.name,
            "private": self.private,
            "defaultBranch": self.default_branch,
            "permission": permission,
            "ref": wanted,
            "sha": sha,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ref_is_the_default_branch_a_branch_or_named_in_full() {
        assert_eq!(RefName::wanted(" ", "main"), "refs/heads/main");
        assert_eq!(RefName::wanted("fix/a", "main"), "refs/heads/fix/a");
        assert_eq!(RefName::wanted("refs/tags/v1", "main"), "refs/tags/v1");
        assert!(RefName::is_plain("refs/heads/fix-1.2_b"));
        assert!(!RefName::is_plain("refs/heads/a..b"));
        assert!(!RefName::is_plain("refs/heads/a^{commit}"));
        assert!(!RefName::is_plain("refs/heads/a b"));
    }

    #[test]
    fn a_page_asks_for_a_branch_or_a_commit() {
        assert!(RefName::is_askable("main"));
        assert!(RefName::is_askable(&"a".repeat(40)));
        assert!(!RefName::is_askable("--output=x"));
        assert!(!RefName::is_askable("main~1"));
    }

    #[test]
    fn a_first_push_makes_its_branch_the_default() {
        let refs = ["refs/tags/v1", "refs/heads/trunk", "refs/heads/zoo"];
        assert_eq!(
            RefName::new_default(&refs, "main").as_deref(),
            Some("trunk")
        );
        assert_eq!(RefName::new_default(&refs, "zoo"), None);
        assert_eq!(RefName::new_default(&refs[..1], "main"), None);
    }
}
