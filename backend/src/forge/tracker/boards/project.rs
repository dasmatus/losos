//! The project a board becomes: its columns the workflow, its people members.

use super::super::store::{Project, ProjectEdit};
use super::super::{key_for, Category};
use super::{category_of, mapped, remember, user_id, Board, Column, Report};
use crate::cloud::convert::Signed;
use crate::forge::db::Permission;
use crate::forge::db::Store;
use rusqlite::{params, Connection};

pub(super) struct BoardProject;

impl BoardProject {
    pub(super) fn board_project(
        store: &Store,
        cloud: &Connection,
        board: &Board,
        report: &mut Report,
    ) -> anyhow::Result<Option<Project>> {
        let columns: Vec<Column> = {
            let mut stmt = cloud.prepare(
                "SELECT id, title, state FROM board_column WHERE board_id = ?1 ORDER BY position, id",
            )?;
            let rows = stmt.query_map([board.id], |r| {
                Ok(Column {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    state: r.get(2)?,
                })
            })?;
            rows.collect::<Result<_, _>>()?
        };
        let known: Option<i64> = {
            let mut conn = store.conn();
            let tx = conn.transaction()?;
            mapped(&tx, "board", board.id)?
        };
        let repo = match board.repo.as_deref().and_then(|r| r.split_once('/')) {
            Some((o, n)) => store.repo(o, n)?,
            None => None,
        };
        let project = match (known, &repo) {
            (Some(id), _) => store.project_by_id(id)?,
            (None, Some(repo)) => Some(super::super::adopt::project_for_repo(store, repo)?),
            (None, None) => BoardProject::new_project(store, board, &columns)?,
        };
        let Some(project) = project else {
            report.skipped.push(format!(
                "board {} ({}): its project is gone",
                board.id, board.title
            ));
            return Ok(None);
        };
        // A repository's board: its columns find the project's states by
        // name, else by what they are.
        {
            let flow = store.workflow(project.id)?;
            let mut conn = store.conn();
            let tx = conn.transaction()?;
            for (i, c) in columns.iter().enumerate() {
                if mapped(&tx, "column", c.id)?.is_some() {
                    continue;
                }
                let cat = category_of(&c.title, c.state.as_deref() == Some("closed"), i == 0);
                let state = flow
                    .iter()
                    .find(|s| s.name.eq_ignore_ascii_case(c.title.trim()))
                    .or_else(|| flow.iter().find(|s| s.category == cat))
                    .or_else(|| flow.first());
                if let Some(s) = state {
                    remember(&tx, "column", c.id, s.id)?;
                }
            }
            remember(&tx, "board", board.id, project.id)?;
            tx.commit()?;
        }
        // People keep what they could do on the board.
        let owner = user_id(store, &board.owner)?;
        if let Some(o) = owner {
            store.set_project_member(project.id, o, Some(crate::forge::db::Permission::Admin))?;
        }
        BoardProject::keep_members(store, cloud, board, &project, owner)?;
        Ok(Some(project))
    }

    /// A board of no repository: a project of its own, its columns the workflow.
    fn new_project(
        store: &Store,
        board: &Board,
        columns: &[Column],
    ) -> anyhow::Result<Option<Project>> {
        let owner = user_id(store, &board.owner)?;
        let key = store.free_project_key(&key_for(&board.title))?;
        let color = board
            .color
            .as_deref()
            .map(|c| {
                if c.starts_with('#') || c.is_empty() {
                    c.to_string()
                } else {
                    format!("#{c}")
                }
            })
            .unwrap_or_default();
        let p = store.create_project(&key, &board.title, "", &color, "private", owner)?;
        if board.archived {
            store.update_project(
                p.id,
                &ProjectEdit {
                    archived: Some(true),
                    ..ProjectEdit::default()
                },
            )?;
        }
        // The board's columns are the workflow.
        let mut conn = store.conn();
        let tx = conn.transaction()?;
        tx.execute("DELETE FROM workflow_states WHERE project_id = ?1", [p.id])?;
        let mut have: Vec<Category> = Vec::new();
        let mut names: Vec<String> = Vec::new();
        for (i, c) in columns.iter().enumerate() {
            let cat = category_of(&c.title, c.state.as_deref() == Some("closed"), i == 0);
            let mut name = c.title.trim().to_string();
            if name.is_empty() || names.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
                name = format!(
                    "{} {}",
                    if name.is_empty() { "Column" } else { &name },
                    i + 1
                );
            }
            names.push(name.clone());
            tx.execute(
                "INSERT INTO workflow_states (project_id, name, category, color, position)
                 VALUES (?1, ?2, ?3, '', ?4)",
                params![p.id, name, cat.as_str(), i.signed()],
            )?;
            remember(&tx, "column", c.id, tx.last_insert_rowid())?;
            have.push(cat);
        }
        // Every workflow can finish and drop an issue.
        for (name, cat, color) in super::super::DEFAULT_STATES {
            let wanted = matches!(
                cat,
                Category::Unstarted | Category::Done | Category::Canceled
            );
            if wanted && !have.contains(cat) && !names.iter().any(|n| n.eq_ignore_ascii_case(name))
            {
                tx.execute(
                    "INSERT INTO workflow_states (project_id, name, category, color, position)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![p.id, name, cat.as_str(), color, 100 + have.len().signed()],
                )?;
                have.push(*cat);
            }
        }
        remember(&tx, "board", board.id, p.id)?;
        tx.commit()?;
        drop(conn);
        store.project_by_id(p.id)
    }

    /// People keep what they could do on the board, or more.
    fn keep_members(
        store: &Store,
        cloud: &Connection,
        board: &Board,
        project: &Project,
        owner: Option<i64>,
    ) -> anyhow::Result<()> {
        let members: Vec<(String, bool, bool)> = {
            let mut stmt = cloud.prepare(
                "SELECT login, can_edit, can_manage FROM board_member WHERE board_id = ?1",
            )?;
            let rows = stmt.query_map([board.id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            rows.collect::<Result<_, _>>()?
        };
        for (login, edit, manage) in members {
            if let Some(u) = user_id(store, &login)? {
                if Some(u) == owner {
                    continue;
                }
                let role = if manage {
                    Permission::Admin
                } else if edit {
                    Permission::Write
                } else {
                    Permission::Read
                };
                let had = store
                    .project_members(project.id)?
                    .into_iter()
                    .find(|(l, _)| l.eq_ignore_ascii_case(&login))
                    .map_or(Permission::None, |(_, p)| p);
                store.set_project_member(project.id, u, Some(role.max(had)))?;
            }
        }
        Ok(())
    }
}
