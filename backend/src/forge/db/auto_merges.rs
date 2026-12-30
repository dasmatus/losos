//! The pull requests that merge by themselves once nothing is in the way.

use super::{Issue, Store, User};
use losos_db::{params, OptionalExtension};
use losos_forge_core::pulls::MergeAsk;
use std::sync::{MutexGuard, PoisonError};

/// Who turned it on for a pull request, and how it is to merge.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(style, head_sha, created),
    copy(user_id, delete_branch, had_checks)
)]
pub(crate) struct AutoMerge {
    user_id: i64,
    /// `merge`, `squash` or `fast-forward`.
    style: String,
    delete_branch: bool,
    /// The head someone who may merge has vouched for.
    head_sha: String,
    /// Whether a head of it had checks: then the next one waits for its own.
    had_checks: bool,
    created: String,
}

impl AutoMerge {
    /// What the Merge button would have sent.
    pub(crate) fn ask(&self) -> MergeAsk {
        MergeAsk::default()
            .with_style(Some(self.style.clone()))
            .with_head_commit_id(Some(self.head_sha.clone()))
            .with_delete_branch(self.delete_branch)
    }
}

impl Store {
    /// The turn to merge: one pull request at a time.
    pub(crate) fn merging(&self) -> MutexGuard<'_, ()> {
        self.merging.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn auto_merge(&self, issue_id: i64) -> anyhow::Result<Option<AutoMerge>> {
        Ok(self
            .conn()
            .query_row(
                "SELECT user_id, style, delete_branch, head_sha, had_checks, created
                 FROM auto_merges WHERE issue_id = ?1",
                [issue_id],
                |r| {
                    Ok(AutoMerge {
                        user_id: r.get(0)?,
                        style: r.get(1)?,
                        delete_branch: r.get(2)?,
                        head_sha: r.get(3)?,
                        had_checks: r.get(4)?,
                        created: r.get(5)?,
                    })
                },
            )
            .optional()?)
    }

    /// `pull` merges by itself, as `user`, once its head is still `head`.
    pub(crate) fn start_auto_merge(
        &self,
        (pull, head): (&Issue, &str),
        user: &User,
        (style, delete_branch): (&str, bool),
    ) -> anyhow::Result<()> {
        self.conn().execute(
            "INSERT INTO auto_merges (issue_id, user_id, style, delete_branch, head_sha, created)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (issue_id) DO UPDATE SET
               user_id = excluded.user_id, style = excluded.style,
               delete_branch = excluded.delete_branch, head_sha = excluded.head_sha,
               created = excluded.created",
            params![
                pull.id(),
                user.id(),
                style,
                delete_branch,
                head,
                crate::forge::now()
            ],
        )?;
        Ok(())
    }

    pub(crate) fn stop_auto_merge(&self, issue_id: i64) -> anyhow::Result<()> {
        self.conn()
            .execute("DELETE FROM auto_merges WHERE issue_id = ?1", [issue_id])?;
        Ok(())
    }

    /// Someone who may merge pushed `head`: that is the commit to merge now.
    pub(crate) fn vouch_auto_merge(&self, issue_id: i64, head: &str) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE auto_merges SET head_sha = ?2 WHERE issue_id = ?1",
            params![issue_id, head],
        )?;
        Ok(())
    }

    /// Its head has checks, so a later one is not merged before its own.
    pub(crate) fn expect_checks(&self, issue_id: i64) -> anyhow::Result<()> {
        self.conn().execute(
            "UPDATE auto_merges SET had_checks = 1 WHERE issue_id = ?1",
            [issue_id],
        )?;
        Ok(())
    }
}
