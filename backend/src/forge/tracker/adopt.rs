//! Issues a repository had before the tracker, taken in.
//!
//! Every repository issue without a tracker issue (one a Forgejo box
//! brought over, or one from before this version) becomes one, in the
//! repository's project, made for it when it has none. It keeps its
//! number, so `#12` of the repository is `SITE-12`, its labels, its first
//! assignee (the rest follow it), its comments and its dates. Open issues
//! land in Todo, closed ones in Done. The repository's row stays as it
//! was: it holds the number and the Forgejo id. Runs on every start and
//! after an import, and changes nothing the second time.

use super::patch::Patch;
use super::store::ProjectEdit;
use super::{key_for, Category};
use crate::forge::db::{Repo, Store};
use issue::WaitingIssue;

/// The project a repository's issues go to, made when it has none: named
/// and keyed after the repository, run by its owner, open to whoever may
/// see the repository.
pub(crate) fn project_for_repo(
    store: &Store,
    repo: &Repo,
) -> anyhow::Result<super::store::Project> {
    if let Some(p) = store.project_of_repo(repo.id)? {
        return Ok(p);
    }
    let key = store.free_project_key(&key_for(&repo.name))?;
    let p = store.create_project(&key, &repo.name, &repo.description, "", "private", None)?;
    store.update_project(
        p.id,
        &ProjectEdit {
            lead: Patch::Set(repo.owner_id),
            ..ProjectEdit::default()
        },
    )?;
    store.link_repo(p.id, repo.id, true)?;
    tracing::info!(project = key.as_str(), repo = %format!("{}/{}", repo.owner, repo.name), "made a project for a repository's issues");
    Ok(store.project_by_id(p.id)?.unwrap_or(p))
}

/// Take in every repository issue that is not a tracker issue yet.
/// # Errors
/// When the work it names fails; the error says why.
pub fn adopt_repo_issues(store: &Store) -> anyhow::Result<usize> {
    let waiting: Vec<i64> = {
        let conn = store.conn();
        let mut stmt = conn.prepare(
            "SELECT DISTINCT i.repo_id FROM issues i
             WHERE i.is_pull = 0 AND NOT EXISTS (SELECT 1 FROM tickets t WHERE t.issue_id = i.id)",
        )?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect::<Result<_, _>>()?
    };
    let mut adopted = 0;
    for repo_id in waiting {
        let Some(repo) = store.repo_by_id(repo_id)? else {
            continue;
        };
        let project = project_for_repo(store, &repo)?;
        let todo = store
            .first_state(project.id, Category::Unstarted)?
            .or(store.first_state(project.id, Category::Backlog)?)
            .ok_or_else(|| anyhow::anyhow!("project {} has no open state", project.key))?;
        let done = store
            .first_state(project.id, Category::Done)?
            .ok_or_else(|| anyhow::anyhow!("project {} has no done state", project.key))?;
        let mut conn = store.conn();
        let tx = conn.transaction()?;
        for issue in WaitingIssue::of_repo(&tx, repo_id)? {
            issue.adopt(&tx, project.id, todo.id, done.id)?;
            adopted += 1;
        }
        tx.commit()?;
    }
    if adopted > 0 {
        tracing::info!(adopted, "repository issues taken into the tracker");
    }
    Ok(adopted)
}

mod issue;

#[cfg(test)]
mod tests;
