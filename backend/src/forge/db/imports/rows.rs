//! The rows of one import, a page of the site's at a time.

use crate::forge::db::{params, Store};
use losos_db::{OptionalExtension, Transaction};
use losos_forge_core::github::{Entry, Label, Pull, Said};
use losos_forge_core::import::Source;
use std::collections::HashMap;

mod reviews;

/// Writes them for one repository. It remembers which review and which line
/// comment became which row, for the replies.
pub(crate) struct Rows<'a> {
    store: &'a Store,
    repo_id: i64,
    source: &'a Source,
    reviews: HashMap<i64, i64>,
    lines: HashMap<i64, i64>,
}

impl<'a> Rows<'a> {
    pub(crate) fn new(store: &'a Store, repo_id: i64, source: &'a Source) -> Rows<'a> {
        Rows {
            store,
            repo_id,
            source,
            reviews: HashMap::new(),
            lines: HashMap::new(),
        }
    }

    /// Runs `write` for every entry in one transaction and counts them.
    fn page<T>(
        &mut self,
        entries: &[T],
        mut write: impl FnMut(&mut Self, &Transaction, &T) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        let mut conn = self.store.conn();
        let tx = conn.write()?;
        for entry in entries {
            write(self, &tx, entry)?;
        }
        tx.execute(
            "UPDATE imports SET count = count + ?2 WHERE repo_id = ?1",
            params![self.repo_id, i64::try_from(entries.len())?],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Issues; the pull requests among them come with [`Rows::pulls`].
    pub(crate) fn issues(&mut self, entries: &[Entry]) -> anyhow::Result<()> {
        self.page(entries, |rows, tx, entry| {
            tx.execute(
                "INSERT INTO issues (repo_id, number, poster_name, title, body, closed,
                                     created, updated, closed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT (repo_id, number) DO NOTHING",
                params![
                    rows.repo_id,
                    entry.number(),
                    rows.source.somebody(entry.author()),
                    entry.title(),
                    entry.body(),
                    entry.closed_at().is_some(),
                    entry.created_at(),
                    entry.updated_at(),
                    entry.closed_at(),
                ],
            )?;
            rows.label(tx, entry.number(), entry.labels())
        })
    }

    /// Pull requests, each with the commit its base was at (`bases`).
    pub(crate) fn pulls(&mut self, pulls: &[(Pull, String)]) -> anyhow::Result<()> {
        self.page(pulls, |rows, tx, (pull, base)| {
            // An open one follows its branches; a closed one stays as it was.
            let kept = !pull.is_open();
            tx.execute(
                "INSERT INTO issues (repo_id, number, poster_name, title, body, closed, is_pull,
                                     head_branch, base_branch, merged, merge_commit, head_sha,
                                     base_sha, merged_at, draft, created, updated, closed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)
                 ON CONFLICT (repo_id, number) DO NOTHING",
                params![
                    rows.repo_id,
                    pull.number(),
                    rows.source.somebody(pull.author()),
                    pull.title(),
                    pull.body(),
                    kept,
                    pull.branch(),
                    pull.base_branch(),
                    pull.is_merged(),
                    pull.merge_commit(),
                    kept.then_some(pull.head()),
                    kept.then_some(base),
                    pull.merged_at(),
                    pull.draft(),
                    pull.created_at(),
                    pull.updated_at(),
                    pull.closed_at(),
                ],
            )?;
            rows.label(tx, pull.number(), pull.labels())
        })
    }

    fn label(&self, tx: &Transaction, number: i64, labels: &[Label]) -> anyhow::Result<()> {
        for label in labels {
            tx.execute(
                "INSERT INTO labels (repo_id, name, color, description) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (repo_id, name) DO NOTHING",
                params![
                    self.repo_id,
                    label.name(),
                    format!("#{}", label.color()),
                    label.description()
                ],
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO issue_labels (issue_id, label_id)
                 SELECT i.id, l.id FROM issues i JOIN labels l ON l.repo_id = i.repo_id
                 WHERE i.repo_id = ?1 AND i.number = ?2 AND l.name = ?3",
                params![self.repo_id, number, label.name()],
            )?;
        }
        Ok(())
    }

    pub(crate) fn comments(&mut self, said: &[Said]) -> anyhow::Result<()> {
        self.page(said, |rows, tx, comment| {
            tx.execute(
                "INSERT INTO issue_comments (issue_id, poster_name, body, created, updated, edited)
                 SELECT id, ?3, ?4, ?5, ?6, CASE WHEN ?5 = ?6 THEN NULL ELSE ?6 END
                 FROM issues WHERE repo_id = ?1 AND number = ?2",
                params![
                    rows.repo_id,
                    comment.number(),
                    rows.source.somebody(comment.author()),
                    comment.body(),
                    comment.created_at(),
                    comment.updated_at(),
                ],
            )?;
            Ok(())
        })
    }

    fn issue(&self, tx: &Transaction, number: Option<i64>) -> anyhow::Result<Option<i64>> {
        let found = tx.query_row(
            "SELECT id FROM issues WHERE repo_id = ?1 AND number = ?2",
            params![self.repo_id, number],
            |row| row.get(0),
        );
        Ok(found.optional()?)
    }
}
