//! What a site says of a repository, whatever the site.

use super::{Site, Source};
use crate::paths::CommitId;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use serde::de::IgnoredAny;
use serde::Deserialize;

/// A repository before it is brought over.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct About {
    source: Source,
    description: String,
    /// `None` of an empty one.
    default_branch: Option<String>,
    /// Not everybody may read it there.
    private: bool,
    fork: bool,
}

/// GitHub's and Forgejo's words.
#[derive(Deserialize)]
struct Github {
    full_name: String,
    description: Option<String>,
    default_branch: Option<String>,
    #[serde(default)]
    private: bool,
    #[serde(default)]
    internal: bool,
    #[serde(default)]
    fork: bool,
}

#[derive(Deserialize)]
struct Gitlab {
    path_with_namespace: String,
    description: Option<String>,
    default_branch: Option<String>,
    /// Left out for somebody who is not signed in.
    visibility: Option<String>,
    forked_from_project: Option<IgnoredAny>,
}

#[derive(Deserialize)]
struct Bitbucket {
    full_name: String,
    description: Option<String>,
    mainbranch: Option<Branch>,
    #[serde(default)]
    is_private: bool,
    parent: Option<IgnoredAny>,
}

#[derive(Deserialize)]
struct Branch {
    name: String,
}

impl About {
    /// The repository `record` describes, on the site of `near`. It may
    /// have moved since its address was written down.
    #[must_use]
    pub fn read(near: &Source, record: serde_json::Value) -> Option<About> {
        let (path, description, default_branch, private, fork) = match near.site() {
            Site::Github | Site::Forgejo => {
                let it: Github = serde_json::from_value(record).ok()?;
                let private = it.private || it.internal;
                let branch = it.default_branch;
                (it.full_name, it.description, branch, private, it.fork)
            }
            Site::Gitlab => {
                let it: Gitlab = serde_json::from_value(record).ok()?;
                let private = it.visibility.is_some_and(|word| word != "public");
                let fork = it.forked_from_project.is_some();
                let path = it.path_with_namespace;
                (path, it.description, it.default_branch, private, fork)
            }
            Site::Bitbucket => {
                let it: Bitbucket = serde_json::from_value(record).ok()?;
                let branch = it.mainbranch.map(|branch| branch.name);
                let fork = it.parent.is_some();
                (it.full_name, it.description, branch, it.is_private, fork)
            }
            Site::Git => return None,
        };
        Some(About {
            source: near.beside(&path)?,
            description: description.unwrap_or_default(),
            default_branch,
            private,
            fork,
        })
    }

    /// The same from what git itself is told first, where a site has no
    /// API: a list of branches that starts with the one a clone gets.
    #[must_use]
    pub fn from_refs(source: &Source, refs: &[u8]) -> Option<About> {
        let start = &refs[..refs.len().min(4096)];
        let start = String::from_utf8_lossy(start);
        let branch = if start.contains("# service=git-upload-pack") {
            start
                .split([' ', '\0', '\n'])
                .find_map(|word| word.strip_prefix("symref=HEAD:refs/heads/"))
                .map(ToOwned::to_owned)
        } else {
            Self::likely(&Self::branches(&String::from_utf8_lossy(refs))?)
        };
        Some(About {
            source: source.clone(),
            description: String::new(),
            default_branch: branch,
            private: false,
            fork: false,
        })
    }

    /// The branches of a repository served as plain files. `None` when
    /// `listed` is no such list.
    fn branches(listed: &str) -> Option<Vec<&str>> {
        let mut names = Vec::new();
        for line in listed.lines() {
            let (commit, name) = line.split_once('\t')?;
            let known = CommitId::is_full(commit) && name.starts_with("refs/");
            names.push(known.then_some(name)?);
        }
        let heads = names
            .iter()
            .filter_map(|name| name.strip_prefix("refs/heads/"))
            .collect();
        (!names.is_empty()).then_some(heads)
    }

    /// Such a list does not say which branch a clone gets.
    fn likely(branches: &[&str]) -> Option<String> {
        let usual = |branch: &&&str| matches!(**branch, "main" | "master");
        let found = branches.iter().find(usual).or_else(|| branches.first());
        found.map(|branch| (*branch).to_owned())
    }
}

#[cfg(test)]
mod tests;
