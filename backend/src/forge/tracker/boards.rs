//! LosOS Cloud's boards, taken into the tracker once
//! (`losos-repos import-boards`, run by `losos-repos-boards-import.service`
//! from a copy of the cloud's database).
//!
//! A board becomes a project, its columns the project's workflow, its cards
//! issues, with their labels, people, due dates, comments and order. A
//! board of a repository fills that repository's project instead, and a
//! card that stood for one of its issues moves that issue to the card's
//! column rather than making a second one. People keep what they could do
//! on the board: managers run the project, editors write, the rest read.
//! Every row taken remembers where it came from (`board_ids`), so a second
//! run changes nothing; nothing in the cloud's database is changed.

use super::Category;
use crate::forge::db::Store;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, Transaction};
use serde::Serialize;
use std::path::Path;

mod cards;
use cards::CardCopy;

mod project;
use project::BoardProject;

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub boards: usize,
    pub projects: Vec<String>,
    pub cards: usize,
    /// Cards that were a repository's issue, which moved instead.
    pub linked: usize,
    pub comments: usize,
    pub skipped: Vec<String>,
}

pub(super) fn rfc3339(secs: i64) -> String {
    chrono::DateTime::from_timestamp(secs, 0)
        .unwrap_or_default()
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

pub(super) fn date(secs: i64) -> String {
    chrono::DateTime::from_timestamp(secs, 0)
        .unwrap_or_default()
        .format("%Y-%m-%d")
        .to_string()
}

/// Where a column's cards are in the flow of work, by what it is called and
/// whether the board said it closes issues.
pub(crate) fn category_of(title: &str, closed: bool, first: bool) -> Category {
    let t = title.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| t.contains(w));
    if closed
        || has(&[
            "done", "closed", "finished", "complete", "hotovo", "erledigt", "fertig",
        ])
    {
        Category::Done
    } else if has(&["cancel", "won't", "wontfix", "zrušen", "abgebrochen"]) {
        Category::Canceled
    } else if has(&["backlog", "someday", "ideas", "nápady", "ideen"]) {
        Category::Backlog
    } else if has(&[
        "doing",
        "progress",
        "review",
        "testing",
        "rozpracované",
        "in arbeit",
    ]) {
        Category::Started
    } else if first || has(&["to do", "todo", "to-do", "next", "open", "urobiť", "zu tun"]) {
        Category::Unstarted
    } else {
        Category::Started
    }
}

pub(super) fn mapped(
    tx: &Transaction<'_>,
    kind: &str,
    cloud_id: i64,
) -> rusqlite::Result<Option<i64>> {
    tx.query_row(
        "SELECT local_id FROM board_ids WHERE kind = ?1 AND cloud_id = ?2",
        params![kind, cloud_id],
        |r| r.get(0),
    )
    .optional()
}

pub(super) fn remember(
    tx: &Transaction<'_>,
    kind: &str,
    cloud_id: i64,
    local: i64,
) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT OR REPLACE INTO board_ids (kind, cloud_id, local_id) VALUES (?1, ?2, ?3)",
        params![kind, cloud_id, local],
    )?;
    Ok(())
}

pub(super) fn user_id(store: &Store, login: &str) -> anyhow::Result<Option<i64>> {
    if crate::forge::names::owner(login).is_err() {
        return Ok(None);
    }
    Ok(Some(store.ensure_user(login, "", "")?.id))
}

pub(super) struct Board {
    id: i64,
    title: String,
    color: Option<String>,
    owner: String,
    repo: Option<String>,
    archived: bool,
}

pub(super) struct Column {
    id: i64,
    title: String,
    state: Option<String>,
}

pub(super) struct Card {
    id: i64,
    column_id: i64,
    position: i64,
    title: String,
    description: String,
    due: Option<i64>,
    link: Option<(String, i64)>,
    archived: bool,
    created: i64,
    updated: i64,
    done_at: Option<i64>,
}

/// Take in the boards of the cloud database at `cloud_db`.
/// # Errors
/// When the work it names fails; the error says why.
pub fn import(store: &Store, cloud_db: &Path) -> anyhow::Result<Report> {
    let cloud = Connection::open_with_flags(cloud_db, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut report = Report::default();
    let has_boards: bool = cloud
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'board'",
            [],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    if !has_boards {
        return Ok(report);
    }
    let boards: Vec<Board> = {
        let mut stmt = cloud
            .prepare("SELECT id, title, color, owner, repo, archived FROM board ORDER BY id")?;
        let rows = stmt.query_map([], |r| {
            Ok(Board {
                id: r.get(0)?,
                title: r.get(1)?,
                color: r.get(2)?,
                owner: r.get(3)?,
                repo: r.get(4)?,
                archived: r.get(5)?,
            })
        })?;
        rows.collect::<Result<_, _>>()?
    };
    for b in boards {
        report.boards += 1;
        let project = BoardProject::board_project(store, &cloud, &b, &mut report)?;
        let Some(project) = project else {
            continue;
        };
        if !report.projects.contains(&project.key) {
            report.projects.push(project.key.clone());
        }
        CardCopy::cards(store, &cloud, &b, &project, &mut report)?;
    }
    Ok(report)
}

/// The project a board goes to, made with the board's columns as its
/// workflow when the board is not a repository's.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::forge::db::Visibility;

    fn cloud_db(dir: &Path, repo_issue: i64) -> std::path::PathBuf {
        let path = dir.join("cloud.db");
        let c = Connection::open(&path).unwrap();
        c.execute_batch(crate::cloud::boards::SCHEMA).unwrap();
        c.execute_batch(&format!(
            "INSERT INTO board (id, title, color, owner, repo, archived, created, updated)
               VALUES (1, 'Garden', '31cc7c', 'notshared', NULL, 0, 1760000000, 1760000000),
                      (2, 'losos', NULL, 'notshared', 'notshared/losos', 0, 1760000000, 1760000000);
             INSERT INTO board_member (board_id, login, can_edit) VALUES (1, 'eva', 1);
             INSERT INTO board_column (id, board_id, title, position, state) VALUES
               (10, 1, 'To do', 0, NULL), (11, 1, 'Doing', 1, NULL), (12, 1, 'Done', 2, 'closed'),
               (20, 2, 'Backlog', 0, 'open'), (21, 2, 'In progress', 1, 'open'), (22, 2, 'Done', 2, 'closed');
             INSERT INTO board_label (id, board_id, name, color) VALUES (5, 1, 'Spring', 'ff9900');
             INSERT INTO card (id, board_id, column_id, position, title, description, due, link_repo,
                               link_number, archived, created, updated, done_at) VALUES
               (100, 1, 10, 0, 'Plant tomatoes', 'After the frost.', 1762000000, NULL, NULL, 0,
                1760000100, 1760000200, NULL),
               (101, 1, 12, 0, 'Buy seeds', '', NULL, NULL, NULL, 0, 1760000100, 1760000300, 1760000300),
               (102, 1, 11, 0, 'Old idea', '', NULL, NULL, NULL, 1, 1760000100, 1760000300, NULL),
               (200, 2, 22, 0, 'Fix the backup script', '', NULL, 'notshared/losos', {repo_issue}, 0,
                1760000100, 1760000300, NULL);
             INSERT INTO card_label (card_id, label_id) VALUES (100, 5);
             INSERT INTO card_assignee (card_id, login) VALUES (100, 'eva'), (100, 'notshared');
             INSERT INTO card_comment (card_id, author, body, created) VALUES
               (100, 'eva', 'I have the pots.', 1760000150);"
        ))
        .unwrap();
        path
    }

    #[test]
    fn boards_become_projects_and_cards_issues_once() {
        let s = Store::in_memory().unwrap();
        let owner = s.ensure_user("notshared", "Matus", "").unwrap();
        let repo = s
            .create_repo(owner.id, "losos", "", Visibility::Private, "main", None)
            .unwrap();
        s.conn()
            .execute(
                "INSERT INTO issues (repo_id, number, poster_id, title, created, updated)
                 VALUES (?1, 12, ?2, 'Fix the backup script', '2026-10-01T00:00:00Z', '2026-10-01T00:00:00Z')",
                params![repo.id, owner.id],
            )
            .unwrap();
        super::super::adopt::adopt_repo_issues(&s).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let db = cloud_db(dir.path(), 12);

        let report = import(&s, &db).unwrap();
        assert_eq!(report.boards, 2);
        assert_eq!(report.cards, 3);
        assert_eq!(report.linked, 1);
        assert_eq!(report.comments, 1);
        assert_eq!(report.projects, ["GAR", "LOS"]);
        let again = import(&s, &db).unwrap();
        assert_eq!(
            (again.cards, again.linked),
            (0, 0),
            "a second run changes nothing"
        );

        let garden = s.project("GAR").unwrap().unwrap();
        assert_eq!(garden.color, "#31cc7c");
        let flow: Vec<(String, Category)> = s
            .workflow(garden.id)
            .unwrap()
            .into_iter()
            .map(|w| (w.name, w.category))
            .collect();
        assert_eq!(
            flow,
            [
                ("To do".to_string(), Category::Unstarted),
                ("Doing".to_string(), Category::Started),
                ("Done".to_string(), Category::Done),
                ("Canceled".to_string(), Category::Canceled),
            ]
        );
        let tickets = s.tickets_of(&[garden.id]).unwrap();
        let plant = tickets
            .iter()
            .find(|t| t.title == "Plant tomatoes")
            .unwrap();
        assert_eq!(plant.assignee.as_deref(), Some("eva"));
        assert_eq!(plant.due.as_deref(), Some("2025-11-01"));
        assert_eq!(plant.labels[0].color, "#ff9900");
        assert_eq!(plant.created, "2025-10-09T08:55:00Z");
        assert_eq!(
            s.ticket_comments(plant.id).unwrap()[0].body,
            "I have the pots."
        );
        assert_eq!(s.subscribers(plant.id).unwrap(), ["eva", "notshared"]);
        let seeds = tickets.iter().find(|t| t.title == "Buy seeds").unwrap();
        assert_eq!(seeds.state.category, Category::Done);
        let old = tickets.iter().find(|t| t.title == "Old idea").unwrap();
        assert_eq!(
            old.state.category,
            Category::Canceled,
            "an archived card was dropped"
        );
        let eva = s.user("eva").unwrap().unwrap();
        let members = s.project_members(garden.id).unwrap();
        assert!(members.contains(&("eva".to_string(), crate::forge::db::Permission::Write)));
        assert_eq!(eva.login, "eva");

        // The repository's board moved its issue to Done instead of copying it.
        let los = s.ticket("LOS", 12).unwrap().unwrap();
        assert_eq!(los.state.category, Category::Done);
        assert!(s.issue(repo.id, 12).unwrap().unwrap().closed);
        assert_eq!(s.tickets_of(&[los.project_id]).unwrap().len(), 1);
    }

    #[test]
    fn columns_are_read_for_what_they_mean() {
        assert_eq!(category_of("Nápady", false, true), Category::Backlog);
        assert_eq!(category_of("Up next", false, false), Category::Unstarted);
        assert_eq!(category_of("Waiting", false, false), Category::Started);
        assert_eq!(category_of("Anything", true, false), Category::Done);
        assert_eq!(category_of("Erledigt", false, false), Category::Done);
    }
}
