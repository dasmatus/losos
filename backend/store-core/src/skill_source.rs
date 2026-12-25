//! A repository of skills on GitHub: how one is named, and the addresses
//! and install references made from it.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use serde::Deserialize;

use crate::{Invalid, Taken, Text};

/// A custom source is only ever `owner/repo[subpath][#ref]`: no scheme, no
/// host, no query, no traversal, no wildcard. It is turned into GitHub's API
/// and raw URLs here, never fetched as given.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(owner, reference), build)]
pub struct SkillSource {
    owner: String,
    repo: String,
    subpath: String,
    reference: String,
}

impl SkillSource {
    /// # Errors
    /// When the source is not of that shape.
    pub fn parse(raw: &str) -> Result<Self, Invalid> {
        let text =
            Text::clean(raw, 300).ok_or_else(|| Invalid::new("not a skill source".into()))?;
        let (path, reference) = text.split_once('#').unwrap_or((text.as_str(), "main"));
        if !reference
            .chars()
            .all(|letter| Self::plain(letter) || letter == '/')
            || reference.starts_with('.')
            || reference.contains("..")
        {
            return Err(Invalid::new("a skill source ref is not usable".into()));
        }
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() < 2 || parts.len() > 10 {
            return Err(Invalid::new("a skill source is owner/repo[subpath]".into()));
        }
        if !parts.iter().all(|part| Self::usable(part)) {
            return Err(Invalid::new(
                "a skill source has a part that is not usable".into(),
            ));
        }
        Ok(Self {
            owner: parts[0].to_string(),
            repo: parts[1].to_string(),
            subpath: parts[2..].join("/"),
            reference: reference.to_string(),
        })
    }

    fn plain(letter: char) -> bool {
        letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_' | '.')
    }

    fn usable(part: &str) -> bool {
        !part.is_empty()
            && part.len() <= 100
            && !part.trim_start_matches('.').is_empty()
            && part.chars().all(Self::plain)
    }

    /// `owner/repo`.
    #[must_use]
    pub fn repository(&self) -> String {
        format!("{}/{}", self.owner, self.repo)
    }

    /// `owner/repo`, with the subpath when the source names one.
    #[must_use]
    pub fn label(&self) -> String {
        if self.subpath.is_empty() {
            self.repository()
        } else {
            format!("{}/{}", self.repository(), self.subpath)
        }
    }

    /// The address of the repository's list of files. `encode` percent-encodes
    /// one path segment.
    #[must_use]
    pub fn tree_url(&self, encode: fn(&str) -> String) -> String {
        format!(
            "https://api.github.com/repos/{}/{}/git/trees/{}?recursive=1",
            self.owner,
            self.repo,
            encode(&self.reference)
        )
    }

    /// The address of one file's text.
    #[must_use]
    pub fn raw_url(&self, path: &str, encode: fn(&str) -> String) -> String {
        let encoded = path.split('/').map(encode).collect::<Vec<_>>().join("/");
        format!(
            "https://raw.githubusercontent.com/{}/{}/{}/{encoded}",
            self.owner, self.repo, self.reference
        )
    }

    /// How the skill whose file is at `path` is installed.
    #[must_use]
    pub fn install_ref(repository: &str, reference: &str, path: &str) -> String {
        let dir = path.rsplit_once('/').map_or(path, |(dir, _)| dir);
        let fragment = if reference == "main" {
            dir.to_string()
        } else {
            format!("{reference}:{dir}")
        };
        format!("git+https://github.com/{repository}.git#{fragment}")
    }

    /// Which skill directories the source contributes, out of its list of
    /// files. The path must be a `SKILL.md` under a named directory, inside the
    /// requested subpath when the source names one.
    #[must_use]
    pub fn skill_paths(&self, tree: &str, taken: &Taken) -> Vec<String> {
        let Ok(tree) = serde_json::from_str::<Tree>(tree) else {
            return Vec::new();
        };
        let mut paths: Vec<String> = tree
            .tree
            .into_iter()
            .filter(|entry| entry.kind == "blob" && self.offers(&entry.path, taken))
            .map(|entry| entry.path)
            .collect();
        paths.sort();
        paths.truncate(6);
        paths
    }

    fn offers(&self, path: &str, taken: &Taken) -> bool {
        let Some(dir) = path.strip_suffix("/SKILL.md") else {
            return false;
        };
        if !self.subpath.is_empty() && !dir.starts_with(&format!("{}/", self.subpath)) {
            return false;
        }
        let name = dir.rsplit('/').next().unwrap_or("");
        !["docx", "pdf", "pptx", "xlsx"]
            .iter()
            .any(|format| name.eq_ignore_ascii_case(format))
            && !taken.holds(name)
            && Text::clean(path, 300).is_some()
    }
}

/// GitHub's answer for a repository's list of files.
#[derive(Debug, Deserialize)]
struct Tree {
    tree: Vec<TreeEntry>,
}

#[derive(Debug, Deserialize)]
struct TreeEntry {
    path: String,
    #[serde(rename = "type")]
    kind: String,
}
