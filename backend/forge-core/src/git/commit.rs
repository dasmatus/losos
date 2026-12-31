//! Commits: naming one, listing them and counting them.

use super::reference::Ref;
use super::words::Words;
use crate::paths::CommitId;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// A commit as the pages list it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, losos_fields::Fields)]
#[fields(get, take(subject), build)]
pub struct Commit {
    sha: String,
    author_name: String,
    author_email: String,
    /// ISO 8601, the author's date.
    date: String,
    subject: String,
    body: String,
}

impl Commit {
    /// The fields [`Commit::parse_log`] reads: a unit separator between two
    /// fields, a record separator after each commit.
    fn format() -> &'static str {
        "--format=%H%x1f%an%x1f%ae%x1f%aI%x1f%s%x1f%b%x1e"
    }

    /// Asks which commit a branch (`refs/heads/<branch>`) or an object id
    /// names.
    #[must_use]
    pub fn resolve_args(rev: &str) -> Vec<String> {
        let full = if CommitId::is_full(rev) {
            rev.to_string()
        } else {
            Ref::head(rev)
        };
        let commit = format!("{full}^{{commit}}");
        Words::of(&["rev-parse", "--verify", "--quiet", &commit])
    }

    /// Asks for the one commit whose id starts with `start`
    /// ([`CommitId::is_start`]).
    #[must_use]
    pub fn starting_args(start: &str) -> Vec<String> {
        let commit = format!("{start}^{{commit}}");
        Words::of(&["rev-parse", "--verify", "--quiet", &commit])
    }

    /// Asks for the first parent of the commit with the whole id `commit`:
    /// what a merge stands on. `None` when that is no whole id.
    #[must_use]
    pub fn parent_args(commit: &str) -> Option<Vec<String>> {
        CommitId::is_full(commit).then(|| Self::starting_args(&format!("{commit}^1")))
    }

    /// Asks for every parent of the commit with the whole id `commit`.
    #[must_use]
    pub fn parents_args(commit: &str) -> Vec<String> {
        Words::of(&["rev-parse", &format!("{commit}^@")])
    }

    /// Asks which files, as one tree, the commit with the whole id `commit`
    /// holds.
    #[must_use]
    pub fn tree_args(commit: &str) -> Vec<String> {
        Words::of(&["rev-parse", "--verify", &format!("{commit}^{{tree}}")])
    }

    /// Commits newest first: those of `to` that `from` lacks, or with no
    /// `from` all of `to`'s, at most `limit`.
    #[must_use]
    pub fn log_args(from: Option<&str>, to: &str, limit: usize) -> Vec<String> {
        let range = match from {
            Some(from) => format!("{from}..{to}"),
            None => to.to_string(),
        };
        let max = format!("--max-count={limit}");
        Words::of(&["log", &max, Self::format(), &range, "--"])
    }

    /// The commits of `to` that touched `path`, newest first, at most
    /// `limit`; renames followed.
    #[must_use]
    pub fn path_log_args(to: &str, path: &str, limit: usize) -> Vec<String> {
        let max = format!("--max-count={limit}");
        Words::of(&["log", &max, "--follow", Self::format(), to, "--", path])
    }

    /// The answer to [`Commit::log_args`] and [`Commit::path_log_args`].
    #[must_use]
    pub fn parse_log(out: &str) -> Vec<Commit> {
        out.split('\x1e')
            .filter_map(|record| {
                let record = record.trim_start_matches('\n');
                let fields: Vec<&str> = record.splitn(6, '\x1f').collect();
                (fields.len() == 6).then(|| Commit {
                    sha: fields[0].to_string(),
                    author_name: fields[1].to_string(),
                    author_email: fields[2].to_string(),
                    date: fields[3].to_string(),
                    subject: fields[4].to_string(),
                    body: fields[5].trim_end().to_string(),
                })
            })
            .collect()
    }

    /// Asks how many commits each of `base` and `head` has that the other
    /// lacks.
    #[must_use]
    pub fn count_args(base: &str, head: &str) -> Vec<String> {
        let range = format!("{base}...{head}");
        Words::of(&["rev-list", "--left-right", "--count", &range])
    }

    /// The answer to [`Commit::count_args`]: (ahead, behind) of the head
    /// against the base.
    #[must_use]
    pub fn parse_counts(out: &str) -> (i64, i64) {
        let mut counts = out
            .split_whitespace()
            .map(|count| count.parse::<i64>().unwrap_or(0));
        let behind = counts.next().unwrap_or(0);
        let ahead = counts.next().unwrap_or(0);
        (ahead, behind)
    }

    /// Writes a commit of `tree` on `parents`; its message is on stdin.
    #[must_use]
    pub fn write_args(tree: &str, parents: &[&str]) -> Vec<String> {
        let mut args = Words::of(&["commit-tree", tree]);
        for parent in parents {
            args.extend(Words::of(&["-p", parent]));
        }
        args
    }

    /// A message as a commit keeps it: one newline at its end.
    #[must_use]
    pub fn message(text: &str) -> String {
        let mut message = text.trim_end().to_string();
        message.push('\n');
        message
    }
}

#[cfg(test)]
mod tests;
