//! Commit statuses: what a check said about a commit, the shape GitHub and
//! Gitea use. Mesh CI writes one per job (`CI / test (push)`), the AI
//! reviewer one per review, and anything with a token that may push can
//! write its own through the API. The pull request page shows the head
//! commit's statuses as its Checks box.
//!
//! One row per repository, commit and context: a new state for the same
//! context replaces the old one.

use super::db::Store;
use losos_states::State;
use rusqlite::params;

pub use losos_forge_core::status::{NewStatus, Status};

/// The table, the third entry of `db::MIGRATIONS`.
pub const MIGRATION: &str = "
    CREATE TABLE commit_statuses (
        id          INTEGER PRIMARY KEY,
        repo_id     INTEGER NOT NULL REFERENCES repos(id) ON DELETE CASCADE,
        sha         TEXT NOT NULL,
        context     TEXT NOT NULL,
        state       TEXT NOT NULL,
        description TEXT NOT NULL DEFAULT '',
        target_url  TEXT NOT NULL DEFAULT '',
        creator     TEXT NOT NULL DEFAULT '',
        created     TEXT NOT NULL,
        updated     TEXT NOT NULL,
        UNIQUE (repo_id, sha, context)
    );
    CREATE INDEX commit_statuses_sha ON commit_statuses (repo_id, sha);
";

/// Write `status` for `sha` in repository `repo_id`.
pub(crate) fn set(
    store: &Store,
    repo_id: i64,
    sha: &str,
    status: &NewStatus,
    creator: &str,
) -> anyhow::Result<()> {
    let now = super::now();
    store.conn().execute(
        "INSERT INTO commit_statuses
           (repo_id, sha, context, state, description, target_url, creator, created, updated)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)
         ON CONFLICT (repo_id, sha, context) DO UPDATE SET
           state = excluded.state, description = excluded.description,
           target_url = excluded.target_url, creator = excluded.creator,
           updated = excluded.updated",
        params![
            repo_id,
            sha.to_ascii_lowercase(),
            status.kept_context(),
            status.state.as_str(),
            status.description,
            status.target_url,
            creator,
            now
        ],
    )?;
    Ok(())
}

/// Every status of `sha`, oldest context first.
pub(crate) fn list(store: &Store, repo_id: i64, sha: &str) -> anyhow::Result<Vec<Status>> {
    let conn = store.conn();
    let mut stmt = conn.prepare(
        "SELECT context, state, description, target_url, creator, created, updated
         FROM commit_statuses WHERE repo_id = ?1 AND sha = ?2 ORDER BY created, context",
    )?;
    let rows = stmt.query_map(params![repo_id, sha.to_ascii_lowercase()], |r| {
        Ok(Status {
            context: r.get(0)?,
            state: State::read(&r.get::<_, String>(1)?),
            description: r.get(2)?,
            target_url: r.get(3)?,
            creator: r.get(4)?,
            created: r.get(5)?,
            updated: r.get(6)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_state_replaces_the_old_one() {
        let store = Store::in_memory().unwrap();
        let user = store.ensure_user("matus", "Matus", "").unwrap();
        let repo = store
            .create_repo(
                user.id,
                "site",
                "",
                crate::forge::db::Visibility::Private,
                "main",
                None,
            )
            .unwrap();
        let sha = "A".repeat(40);
        let mut s = NewStatus {
            state: State::Pending,
            context: "CI / build (push)".into(),
            description: "Waiting for a box".into(),
            target_url: "/ci/runs/1".into(),
        };
        assert!(s.fault().is_none());
        set(&store, repo.id, &sha, &s, "losos-ci").unwrap();
        s.state = State::Success;
        set(&store, repo.id, &sha, &s, "losos-ci").unwrap();
        let all = list(&store, repo.id, &sha.to_lowercase()).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].state, State::Success);
        assert_eq!(Status::combined(&all), "success");
    }
}
