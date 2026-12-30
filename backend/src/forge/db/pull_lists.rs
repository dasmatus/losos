//! What a list of pull requests shows beside each one, one query for each
//! kind of thing over the whole list.

use super::issue_lists::Listed;
use super::{IssueFilter, Review, ReviewState, Store};
use losos_db::ParamsFromIter;
use losos_forge_core::pulls::CheckTally;
use losos_states::State;
use std::collections::HashMap;

impl Store {
    /// How many pull requests are open, and how many closed.
    pub(crate) fn pull_counts(&self, repo_id: i64) -> anyhow::Result<(i64, i64)> {
        Ok(self.conn().query_row(
            "SELECT COUNT(CASE WHEN closed = 0 THEN 1 END), COUNT(CASE WHEN closed = 1 THEN 1 END)
             FROM issues WHERE repo_id = ?1 AND is_pull = 1",
            [repo_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?)
    }

    /// How many comments each has, by its id.
    pub(crate) fn comment_counts(
        &self,
        repo_id: i64,
        filter: IssueFilter,
    ) -> anyhow::Result<HashMap<i64, i64>> {
        let query = (
            "COUNT(*)",
            "JOIN issue_comments c ON c.issue_id = i.id",
            "GROUP BY i.id",
        );
        let rows = Listed::new(repo_id, filter).rows(self, query, Listed::only::<i64>)?;
        Ok(rows.into_iter().collect())
    }

    /// The reviews of each, oldest first, without what they say.
    pub(crate) fn reviews_listed(
        &self,
        repo_id: i64,
        filter: IssueFilter,
    ) -> anyhow::Result<HashMap<i64, Vec<Review>>> {
        let query = (
            "r.id, COALESCE(u.login, r.reviewer_name), r.state, r.commit_id, r.created",
            "JOIN reviews r ON r.issue_id = i.id LEFT JOIN users u ON u.id = r.reviewer_id",
            "ORDER BY r.created, r.id",
        );
        Listed::new(repo_id, filter).grouped(self, query, |row| {
            let state: String = row.get(3)?;
            Ok(Review::build()
                .id(row.get(1)?)
                .issue_id(row.get(0)?)
                .reviewer(row.get(2)?)
                .state(ReviewState::parse(&state).unwrap_or(ReviewState::Commented))
                .body(String::new())
                .commit_id(row.get(4)?)
                .created(row.get(5)?)
                .done())
        })
    }

    /// Who was asked to review each and has not yet.
    pub(crate) fn review_requests_listed(
        &self,
        repo_id: i64,
        filter: IssueFilter,
    ) -> anyhow::Result<HashMap<i64, Vec<String>>> {
        let query = (
            "u.login",
            "JOIN review_requests q ON q.issue_id = i.id JOIN users u ON u.id = q.user_id",
            "",
        );
        Listed::new(repo_id, filter).grouped(self, query, Listed::only::<String>)
    }

    /// How many issues each pull request is linked to, by its number. Only
    /// those of the repository's own project: whoever reads the repository
    /// may read them, and the others are not theirs to count.
    pub(crate) fn linked_issue_counts(&self, repo_id: i64) -> anyhow::Result<HashMap<i64, i64>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT CAST(l.target AS INTEGER), COUNT(*)
             FROM ticket_links l JOIN tickets t ON t.id = l.ticket_id
             JOIN project_repos p ON p.project_id = t.project_id AND p.repo_id = l.repo_id
             WHERE l.repo_id = ?1 AND l.kind = 'pull' GROUP BY l.target",
        )?;
        let rows = stmt.query_map([repo_id], |row| Ok((row.get(0)?, row.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The checks on each of `commits`, counted. One without any is left out.
    pub(crate) fn check_tallies(
        &self,
        repo_id: i64,
        commits: &[&str],
    ) -> anyhow::Result<HashMap<String, CheckTally>> {
        let mut tallies: HashMap<String, CheckTally> = HashMap::new();
        if commits.is_empty() {
            return Ok(tallies);
        }
        let places = vec!["?"; commits.len()].join(",");
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT sha, state, COUNT(*) FROM commit_statuses
             WHERE repo_id = {repo_id} AND sha IN ({places}) GROUP BY sha, state"
        ))?;
        let rows = stmt.query_map(ParamsFromIter::new(commits), |row| {
            Ok((row.get(0)?, row.get::<_, String>(1)?, row.get(2)?))
        })?;
        for row in rows {
            let (sha, state, many): (String, String, i64) = row?;
            tallies
                .entry(sha)
                .or_default()
                .add(State::read(&state), many);
        }
        Ok(tallies)
    }
}
