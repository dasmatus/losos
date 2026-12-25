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

use crate::forge::db::Store;
use losos_db::{params, Open, OptionalExtension, Transaction};
use losos_forge_core::tracker::boards::Board;
pub use losos_forge_core::tracker::boards::Report;
use std::path::Path;

mod cards;
use cards::CardCopy;

mod project;
use project::BoardProject;

pub(super) fn mapped(
    tx: &Transaction<'_>,
    kind: &str,
    cloud_id: i64,
) -> losos_db::Result<Option<i64>> {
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
) -> losos_db::Result<()> {
    tx.execute(
        "INSERT OR REPLACE INTO board_ids (kind, cloud_id, local_id) VALUES (?1, ?2, ?3)",
        params![kind, cloud_id, local],
    )?;
    Ok(())
}

pub(super) fn user_id(store: &Store, login: &str) -> anyhow::Result<Option<i64>> {
    if losos_forge_core::Names::owner(login).is_err() {
        return Ok(None);
    }
    Ok(Some(store.ensure_user(login, "", "")?.id()))
}

/// Take in the boards of the cloud database at `cloud_db`.
/// # Errors
/// When the work it names fails; the error says why.
pub fn import(store: &Store, cloud_db: &Path) -> anyhow::Result<Report> {
    let cloud = Open::new().read_only().at(cloud_db)?;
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
            Ok(Board::build()
                .id(r.get(0)?)
                .title(r.get(1)?)
                .color(r.get(2)?)
                .owner(r.get(3)?)
                .repo(r.get(4)?)
                .archived(r.get(5)?)
                .done())
        })?;
        rows.collect::<Result<_, _>>()?
    };
    for b in boards {
        *report.boards_mut() += 1;
        let project = BoardProject::board_project(store, &cloud, &b, &mut report)?;
        let Some(project) = project else {
            continue;
        };
        if !report.projects().contains(project.key()) {
            report.projects_mut().push(project.key().clone());
        }
        CardCopy::cards(store, &cloud, &b, &project, &mut report)?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests;
