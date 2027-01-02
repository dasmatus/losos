//! The reviews of an imported pull request and their comments on lines.

use super::Rows;
use crate::forge::db::params;
use losos_forge_core::github::{Line, Reviewed};

impl Rows<'_> {
    /// The verdicts on pull request `number`.
    pub(crate) fn reviews(&mut self, number: i64, reviews: &[Reviewed]) -> anyhow::Result<()> {
        self.page(reviews, |rows, tx, review| {
            let (Some(state), Some(created)) = (review.state(), review.submitted_at()) else {
                return Ok(());
            };
            let Some(issue_id) = rows.issue(tx, Some(number))? else {
                return Ok(());
            };
            tx.execute(
                "INSERT INTO reviews (issue_id, reviewer_name, state, body, commit_id, created)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    issue_id,
                    rows.source.somebody(review.author()),
                    state.as_str(),
                    review.body(),
                    review.commit(),
                    created
                ],
            )?;
            rows.reviews.insert(review.id(), tx.last_insert_rowid());
            Ok(())
        })
    }

    /// Comments on lines, the older first, so that a reply finds what it
    /// answers.
    pub(crate) fn lines(&mut self, lines: &[Line]) -> anyhow::Result<()> {
        self.page(lines, |rows, tx, line| {
            let Some(issue_id) = rows.issue(tx, line.number())? else {
                return Ok(());
            };
            let reply_to = line
                .in_reply_to_id()
                .and_then(|id| rows.lines.get(&id).copied());
            let review = line.pull_request_review_id();
            tx.execute(
                "INSERT INTO review_comments (issue_id, review_id, reply_to, poster_name, path,
                                              line, side, commit_id, body, created)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    issue_id,
                    review.and_then(|id| rows.reviews.get(&id).copied()),
                    reply_to,
                    rows.source.somebody(line.author()),
                    line.path(),
                    line.line(),
                    line.side().as_str(),
                    line.commit(),
                    line.body(),
                    line.created_at(),
                ],
            )?;
            rows.lines.insert(line.id(), tx.last_insert_rowid());
            Ok(())
        })
    }
}
