//! A repository's issues and pull requests as lists, read in a fixed number
//! of queries however long the list is.

use super::{issue_row, params, Issue, IssueFilter, Label, Store, ISSUE_COLS};
use losos_db::{FromSql, Row};
use std::collections::HashMap;

/// Which issues a query beside the list is about, as SQL knows them.
pub(super) struct Listed {
    repo_id: i64,
    filter: IssueFilter,
}

impl Listed {
    pub(super) fn new(repo_id: i64, filter: IssueFilter) -> Listed {
        Listed { repo_id, filter }
    }

    /// `SELECT i.id, <what>` over the listed issues `i` joined with `from`,
    /// then `end`: every row, with the issue it is about.
    pub(super) fn rows<Out>(
        &self,
        store: &Store,
        (what, from, end): (&str, &str, &str),
        read: fn(&Row<'_>) -> losos_db::Result<Out>,
    ) -> anyhow::Result<Vec<(i64, Out)>> {
        let conn = store.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT i.id, {what} FROM issues i {from}
             WHERE i.repo_id = ?1 AND (?2 IS NULL OR i.closed = ?2)
               AND (?3 IS NULL OR i.is_pull = ?3) {end}"
        ))?;
        let values = params![self.repo_id, self.filter.closed(), self.filter.pulls()];
        let rows = stmt.query_map(values, |row| Ok((row.get(0)?, read(row)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The same rows, those of one issue together and in their order.
    pub(super) fn grouped<Out>(
        &self,
        store: &Store,
        query: (&str, &str, &str),
        read: fn(&Row<'_>) -> losos_db::Result<Out>,
    ) -> anyhow::Result<HashMap<i64, Vec<Out>>> {
        let mut groups: HashMap<i64, Vec<Out>> = HashMap::new();
        for (issue_id, one) in self.rows(store, query, read)? {
            groups.entry(issue_id).or_default().push(one);
        }
        Ok(groups)
    }

    /// The one value beside the id.
    pub(super) fn only<Out: FromSql>(row: &Row<'_>) -> losos_db::Result<Out> {
        row.get(1)
    }
}

impl Store {
    /// A repository's issues, newest first, with their labels and assignees.
    pub(crate) fn issues(&self, repo_id: i64, filter: IssueFilter) -> anyhow::Result<Vec<Issue>> {
        let mut issues: Vec<Issue> = {
            let conn = self.conn();
            let mut stmt = conn.prepare(&format!(
                "SELECT {ISSUE_COLS} FROM issues i LEFT JOIN users u ON u.id = i.poster_id
                 WHERE i.repo_id = ?1 AND (?2 IS NULL OR i.closed = ?2)
                   AND (?3 IS NULL OR i.is_pull = ?3)
                 ORDER BY i.number DESC"
            ))?;
            let values = params![repo_id, filter.closed(), filter.pulls()];
            let rows = stmt.query_map(values, issue_row)?;
            rows.collect::<Result<_, _>>()?
        };
        let listed = Listed::new(repo_id, filter);
        let mut labels = listed.grouped(
            self,
            (
                "l.id, l.name, l.color, l.description",
                "JOIN issue_labels il ON il.issue_id = i.id JOIN labels l ON l.id = il.label_id",
                "ORDER BY l.name",
            ),
            |row| {
                Ok(Label::build()
                    .id(row.get(1)?)
                    .name(row.get(2)?)
                    .color(row.get(3)?)
                    .description(row.get(4)?)
                    .done())
            },
        )?;
        let mut assignees = listed.grouped(
            self,
            (
                "u.login",
                "JOIN issue_assignees a ON a.issue_id = i.id JOIN users u ON u.id = a.user_id",
                "ORDER BY u.lower_login",
            ),
            Listed::only::<String>,
        )?;
        for issue in &mut issues {
            issue.set_labels(labels.remove(&issue.id()).unwrap_or_default());
            issue.set_assignees(assignees.remove(&issue.id()).unwrap_or_default());
        }
        Ok(issues)
    }
}
