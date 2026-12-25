//! Git commits and tags split into the SHA-1s they name and the
//! bytes speedrun keeps verbatim.

use speedrun_core::object::Commit;

use crate::error::{Area, Result};
use crate::prelude::*;

use super::sha::GitSha;

/// A git commit: tree, parents, then everything after them.
#[derive(losos_fields::Fields)]
#[fields(get(parents, rest), copy(tree), take(rest))]
pub(super) struct RawCommit {
    tree: GitSha,
    parents: Vec<GitSha>,
    rest: Vec<u8>,
}

/// A git tag: its target, then everything after the `object` line.
#[derive(losos_fields::Fields)]
#[fields(get(rest), copy(target), take(rest))]
pub(super) struct RawTag {
    target: GitSha,
    rest: Vec<u8>,
}

/// The readable copy of a commit: author, time, message.
#[derive(losos_fields::Fields)]
#[fields(get, parts)]
pub(super) struct Described {
    author: String,
    time: i64,
    message: String,
}

impl RawCommit {
    pub(super) fn parse(raw: &[u8]) -> Result<RawCommit> {
        let mut rest = raw;
        let mut take = |prefix: &str| -> Option<GitSha> {
            let line = rest.strip_prefix(prefix.as_bytes())?;
            let (sha, after) = (line.get(..40)?, line.get(40..)?);
            let after = after.strip_prefix(b"\n")?;
            let sha = GitSha::parse(std::str::from_utf8(sha).ok()?).ok()?;
            rest = after;
            Some(sha)
        };
        let tree = take("tree ").ok_or_else(|| Area::Mirror.fail("malformed git commit"))?;
        let mut parents = Vec::new();
        while let Some(p) = take("parent ") {
            parents.push(p);
        }
        Ok(RawCommit {
            tree,
            parents,
            rest: rest.to_vec(),
        })
    }

    /// Git's bytes for a commit with these SHA-1s and `rest`.
    pub(super) fn write(tree: GitSha, parents: &[GitSha], rest: &[u8]) -> Vec<u8> {
        let mut out = format!("tree {tree}\n").into_bytes();
        for p in parents {
            out.extend_from_slice(format!("parent {p}\n").as_bytes());
        }
        out.extend_from_slice(rest);
        out
    }

    /// What `rest` says, for speedrun's own commands to show.
    pub(super) fn describe(&self) -> Described {
        let text = String::from_utf8_lossy(&self.rest);
        let (headers, message) = text.split_once("\n\n").unwrap_or((&text, ""));
        let mut out = Described {
            author: "unknown".into(),
            time: 0,
            message: message.into(),
        };
        if let Some(a) = headers.lines().find_map(|l| l.strip_prefix("author ")) {
            out.author = a.to_string();
            if let Some(end) = a.rfind('>') {
                out.author = a[..=end].to_string();
                let time = a[end + 1..].split_whitespace().next();
                out.time = time.and_then(|t| t.parse().ok()).unwrap_or(0);
            }
        }
        out
    }

    /// Git's `rest` for a commit speedrun made itself: author and
    /// committer from its author line, UTC, so the same snapshot
    /// always exports to the same SHA-1.
    pub(super) fn synthesize(c: &Commit) -> Vec<u8> {
        let ident = c.author().git_ident(c.time());
        let mut out = format!("author {ident}\ncommitter {ident}\n\n{}", c.message());
        if !c.message().ends_with('\n') {
            out.push('\n');
        }
        out.into_bytes()
    }
}

impl RawTag {
    pub(super) fn parse(raw: &[u8]) -> Result<RawTag> {
        let bad = || Area::Mirror.fail("malformed git tag");
        let line = raw.strip_prefix(b"object ").ok_or_else(bad)?;
        let sha = line.get(..40).ok_or_else(bad)?;
        let rest = line
            .get(40..)
            .and_then(|r| r.strip_prefix(b"\n"))
            .ok_or_else(bad)?;
        let target = GitSha::parse(std::str::from_utf8(sha).map_err(|_| bad())?)?;
        Ok(RawTag {
            target,
            rest: rest.to_vec(),
        })
    }

    pub(super) fn write(target: GitSha, rest: &[u8]) -> Vec<u8> {
        let mut out = format!("object {target}\n").into_bytes();
        out.extend_from_slice(rest);
        out
    }
}
