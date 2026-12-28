//! Following the published tree: which commit, and whether to take it.

use alloc::format;
use alloc::string::{String, ToString};

/// Where the box follows the published tree from.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Upstream {
    /// A Git URL (`losos.configRepo.upstream.url`).
    url: String,
    /// The branch, `main` when none is set.
    branch: String,
}

impl Upstream {
    /// `None` when `url` is unset or blank: following is off.
    #[must_use]
    pub fn from_settings(url: Option<&str>, branch: Option<&str>) -> Option<Self> {
        let given = |raw: Option<&str>| {
            raw.map(str::trim)
                .filter(|text| !text.is_empty())
                .map(ToString::to_string)
        };
        Some(Upstream {
            url: given(url)?,
            branch: given(branch).unwrap_or_else(|| "main".to_string()),
        })
    }

    /// `dasmatus/losos main`, for the commit subject and the pane: the last
    /// two path segments of the URL without `.git`, then the branch.
    #[must_use]
    pub fn label(&self) -> String {
        let trimmed = self.url.trim_end_matches('/').trim_end_matches(".git");
        let mut parts = trimmed.rsplit(['/', ':']);
        let repo = parts.next().unwrap_or(trimmed);
        let name = match parts.next() {
            Some(owner) if !owner.is_empty() => format!("{owner}/{repo}"),
            _ => repo.to_string(),
        };
        format!("{name} {}", self.branch)
    }
}

/// What the last follow recorded.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct FollowMark {
    /// The published commit it took.
    upstream: String,
    /// The commit it made on the box's own branch.
    followed: String,
}

/// What one look at the published branch calls for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FollowPlan {
    /// The box already has the published commit it would take.
    UpToDate,
    /// Somebody changed files other than [`super::BoxFile`]'s since the last
    /// follow, in a push from a clone. Following would overwrite them, so
    /// the box keeps its tree and says so.
    Kept,
    /// The published commit was cut from an older main than the one the box
    /// has: it moved to a slower channel. Migrations do not run backwards,
    /// so the box keeps its tree until the channel passes it.
    Holding,
    /// Take the published tree.
    Follow,
}

impl FollowPlan {
    /// Decide from the fetched head, the last mark, whether the tree was
    /// edited outside the box's own files since that mark (or since the
    /// install), and whether the fetched head is older than the marked one
    /// by [`ChannelBase::of`].
    #[must_use]
    pub fn decide(
        fetched: &str,
        mark: Option<&FollowMark>,
        edited_outside: bool,
        older: bool,
    ) -> Self {
        match mark {
            _ if edited_outside => FollowPlan::Kept,
            Some(mark) if mark.upstream == fetched => FollowPlan::UpToDate,
            Some(_) if older => FollowPlan::Holding,
            _ => FollowPlan::Follow,
        }
    }
}

/// The main commit a release channel's commit was cut from.
///
/// The box fetches one commit deep and cannot ask Git whether one descends
/// from another, so it compares times. `.github/scripts/channels.py` writes
/// `Channel-Base: <sha> <unix seconds>` into each commit of a channel.
pub struct ChannelBase;

impl ChannelBase {
    /// When that main commit was made, in unix seconds: the last trailer of
    /// `message`, else `committed_at`, as a commit of main carries none.
    #[must_use]
    pub fn of(committed_at: i64, message: &str) -> i64 {
        message
            .lines()
            .rev()
            .filter_map(|line| line.trim().strip_prefix("Channel-Base:"))
            .find_map(|rest| rest.split_whitespace().nth(1)?.parse().ok())
            .unwrap_or(committed_at)
    }
}
