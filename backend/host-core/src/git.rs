//! git's arguments and answers that both of the box's kinds of repository
//! use: its configuration's and one per app.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use anyhow::bail;
use losos_state_core::config_repo::{BoxFile, ChannelBase, LogEntry};

/// Reads and writes for git.
#[derive(Debug, Clone, Copy)]
pub struct Git;

impl Git {
    /// The line of a credential store that signs `user` in at `url`.
    #[must_use]
    pub fn credential(url: &str, user: &str, token: &str) -> String {
        let (scheme, host) = url.split_once("://").unwrap_or(("http", url));
        format!("{scheme}://{user}:{token}@{}\n", host.trim_end_matches('/'))
    }

    /// `git log`'s arguments for the last `count` commits.
    #[must_use]
    pub fn log_args(count: usize) -> [String; 3] {
        [
            "log".to_string(),
            format!("-n{count}"),
            "--format=%H%x1f%cI%x1f%s".to_string(),
        ]
    }

    /// The commits [`Git::log_args`] printed.
    #[must_use]
    pub fn log(text: &str) -> Vec<LogEntry> {
        text.lines()
            .filter_map(|line| {
                let mut parts = line.splitn(3, '\x1f').map(ToString::to_string);
                Some(
                    LogEntry::build()
                        .sha(parts.next()?)
                        .when(parts.next()?)
                        .subject(parts.next().unwrap_or_default())
                        .done(),
                )
            })
            .collect()
    }

    /// `git log`'s arguments for one commit's time and message.
    #[must_use]
    pub fn base_args(sha: &str) -> [&str; 6] {
        ["log", "-1", "--no-walk", "--format=%ct%x00%B", sha, "--"]
    }

    /// The time of the main commit a channel's commit was cut from, out of
    /// what [`Git::base_args`] printed.
    #[must_use]
    pub fn base(text: &str) -> Option<i64> {
        let (time, message) = text.split_once('\0')?;
        let time = time.trim().parse().ok()?;
        Some(ChannelBase::of(time, message))
    }

    /// The answer of a question git answers by its exit: 0 or 1.
    ///
    /// # Errors
    /// With `asked` and what git said, for any other exit.
    pub fn verdict(code: Option<i32>, asked: &str, said: &[u8]) -> anyhow::Result<bool> {
        match code {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => bail!("{asked}: {}", crate::output::Output::first_line(said)),
        }
    }

    /// Whether `git show rev:path` failed because the path is not in the
    /// commit, by its first line.
    #[must_use]
    pub fn is_absent(why: &str) -> bool {
        [
            "does not exist",
            "existiert nicht",
            "exists on disk, but not in",
        ]
        .iter()
        .any(|sentence| why.contains(sentence))
    }

    /// `git diff`'s arguments for whether anything but the box's own files
    /// changed between `base` and HEAD.
    #[must_use]
    pub fn edited_args(base: &str) -> Vec<String> {
        let own = BoxFile::all().map(|file| format!(":(exclude){}", file.path()));
        ["diff", "--quiet", base, "HEAD", "--", "."]
            .map(ToString::to_string)
            .into_iter()
            .chain(own)
            .collect()
    }

    /// `git fetch`'s arguments for the newest tree of `branch` at `url`,
    /// into `into`.
    // Shallow: the box needs the tree, never the project's history. A link
    // that stalls gives up after a minute instead of holding the nightly
    // update, and the state lock, forever.
    #[must_use]
    pub fn newest_args(url: &str, branch: &str, into: &str) -> Vec<String> {
        [
            "-c",
            "http.lowSpeedLimit=1000",
            "-c",
            "http.lowSpeedTime=60",
            "fetch",
            "-q",
            "--depth",
            "1",
            "--no-tags",
            url,
            &format!("+refs/heads/{branch}:{into}"),
        ]
        .map(ToString::to_string)
        .to_vec()
    }
}
