//! LosOS Repos's issues: one tracker across the box's repositories, in the
//! shape of Linear and Jira.
//!
//! An issue belongs to a project, which has a key, so an issue has a name
//! that is the same everywhere: `LOS-12`. A project has its own workflow
//! (states, each in one of five categories), labels, cycles and members,
//! and may be linked to repositories. An issue of a linked repository also
//! has the repository's number (`#12`): its row in `issues` is kept as the
//! number's registry, so pull requests are still numbered after it.
//!
//! What moves an issue besides people: a commit or pull request that names
//! it (`Fixes LOS-12`, `Closes #12`) links to it, and closes it when the
//! commit reaches the default branch or the pull request is merged
//! ([`hooks`], the words in [`losos_forge_core::tracker::refs`]). Everyone who opened, was given,
//! commented on or was mentioned in an issue follows it in their inbox.
//!
//! Where it came from: the issues a repository had before ([`adopt`], on
//! every start) and the boards of LosOS Cloud ([`boards`], once, by
//! `losos-repos import-boards`).

pub mod adopt;
pub mod api;
pub mod boards;
pub mod hooks;
pub mod pull_issue;
pub mod store;

use losos_forge_core::tracker::records::Ticket;
pub use losos_forge_core::tracker::{Category, Patch};

/// The tables, the seventh entry of `db::MIGRATIONS`.
pub const MIGRATION: &str = "
    CREATE TABLE projects (
        id          INTEGER PRIMARY KEY,
        key         TEXT NOT NULL UNIQUE,
        name        TEXT NOT NULL,
        description TEXT NOT NULL DEFAULT '',
        color       TEXT NOT NULL DEFAULT '',
        lead_id     INTEGER REFERENCES users(id) ON DELETE SET NULL,
        visibility  TEXT NOT NULL DEFAULT 'private'
                    CHECK (visibility IN ('private', 'internal')),
        next_number INTEGER NOT NULL DEFAULT 1,
        archived    INTEGER NOT NULL DEFAULT 0,
        created     TEXT NOT NULL,
        updated     TEXT NOT NULL
    );
    CREATE TABLE project_members (
        project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
        user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        role       TEXT NOT NULL CHECK (role IN ('read', 'write', 'admin')),
        PRIMARY KEY (project_id, user_id)
    );
    CREATE TABLE project_repos (
        project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
        repo_id    INTEGER NOT NULL UNIQUE REFERENCES repos(id) ON DELETE CASCADE,
        PRIMARY KEY (project_id, repo_id)
    );
    CREATE TABLE workflow_states (
        id         INTEGER PRIMARY KEY,
        project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
        name       TEXT NOT NULL,
        category   TEXT NOT NULL
                   CHECK (category IN ('backlog', 'unstarted', 'started', 'done', 'canceled')),
        color      TEXT NOT NULL DEFAULT '',
        position   INTEGER NOT NULL,
        UNIQUE (project_id, name)
    );
    CREATE TABLE project_labels (
        id          INTEGER PRIMARY KEY,
        project_id  INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
        name        TEXT NOT NULL,
        color       TEXT NOT NULL DEFAULT '',
        description TEXT NOT NULL DEFAULT '',
        UNIQUE (project_id, name)
    );
    CREATE TABLE cycles (
        id         INTEGER PRIMARY KEY,
        project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
        number     INTEGER NOT NULL,
        name       TEXT NOT NULL DEFAULT '',
        starts     TEXT NOT NULL,
        ends       TEXT NOT NULL,
        UNIQUE (project_id, number)
    );
    CREATE TABLE tickets (
        id           INTEGER PRIMARY KEY,
        project_id   INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
        number       INTEGER NOT NULL,
        title        TEXT NOT NULL,
        body         TEXT NOT NULL DEFAULT '',
        state_id     INTEGER NOT NULL REFERENCES workflow_states(id),
        priority     INTEGER NOT NULL DEFAULT 0 CHECK (priority BETWEEN 0 AND 4),
        estimate     INTEGER,
        assignee_id  INTEGER REFERENCES users(id) ON DELETE SET NULL,
        creator_id   INTEGER REFERENCES users(id) ON DELETE SET NULL,
        creator_name TEXT NOT NULL DEFAULT '',
        cycle_id     INTEGER REFERENCES cycles(id) ON DELETE SET NULL,
        parent_id    INTEGER REFERENCES tickets(id) ON DELETE SET NULL,
        due          TEXT,
        sort         REAL NOT NULL DEFAULT 0,
        issue_id     INTEGER UNIQUE REFERENCES issues(id) ON DELETE SET NULL,
        created      TEXT NOT NULL,
        updated      TEXT NOT NULL,
        started_at   TEXT,
        completed_at TEXT,
        canceled_at  TEXT,
        UNIQUE (project_id, number)
    );
    CREATE INDEX tickets_state ON tickets (state_id);
    CREATE INDEX tickets_assignee ON tickets (assignee_id);
    CREATE INDEX tickets_parent ON tickets (parent_id);
    CREATE TABLE ticket_labels (
        ticket_id INTEGER NOT NULL REFERENCES tickets(id) ON DELETE CASCADE,
        label_id  INTEGER NOT NULL REFERENCES project_labels(id) ON DELETE CASCADE,
        PRIMARY KEY (ticket_id, label_id)
    );
    CREATE TABLE ticket_comments (
        id          INTEGER PRIMARY KEY,
        ticket_id   INTEGER NOT NULL REFERENCES tickets(id) ON DELETE CASCADE,
        author_id   INTEGER REFERENCES users(id) ON DELETE SET NULL,
        author_name TEXT NOT NULL DEFAULT '',
        body        TEXT NOT NULL,
        created     TEXT NOT NULL,
        updated     TEXT NOT NULL
    );
    CREATE INDEX ticket_comments_ticket ON ticket_comments (ticket_id);
    CREATE TABLE ticket_relations (
        id      INTEGER PRIMARY KEY,
        from_id INTEGER NOT NULL REFERENCES tickets(id) ON DELETE CASCADE,
        to_id   INTEGER NOT NULL REFERENCES tickets(id) ON DELETE CASCADE,
        kind    TEXT NOT NULL CHECK (kind IN ('blocks', 'relates', 'duplicates')),
        created TEXT NOT NULL,
        UNIQUE (from_id, to_id, kind),
        CHECK (from_id <> to_id)
    );
    CREATE TABLE ticket_links (
        id         INTEGER PRIMARY KEY,
        ticket_id  INTEGER NOT NULL REFERENCES tickets(id) ON DELETE CASCADE,
        repo_id    INTEGER NOT NULL REFERENCES repos(id) ON DELETE CASCADE,
        kind       TEXT NOT NULL CHECK (kind IN ('commit', 'pull')),
        target     TEXT NOT NULL,
        title      TEXT NOT NULL DEFAULT '',
        actor_name TEXT NOT NULL DEFAULT '',
        closes     INTEGER NOT NULL DEFAULT 0,
        created    TEXT NOT NULL,
        UNIQUE (ticket_id, repo_id, kind, target)
    );
    CREATE TABLE ticket_activity (
        id         INTEGER PRIMARY KEY,
        ticket_id  INTEGER NOT NULL REFERENCES tickets(id) ON DELETE CASCADE,
        actor_id   INTEGER REFERENCES users(id) ON DELETE SET NULL,
        actor_name TEXT NOT NULL DEFAULT '',
        kind       TEXT NOT NULL,
        detail     TEXT NOT NULL DEFAULT '{}',
        created    TEXT NOT NULL
    );
    CREATE INDEX ticket_activity_ticket ON ticket_activity (ticket_id);
    CREATE TABLE ticket_subscribers (
        ticket_id INTEGER NOT NULL REFERENCES tickets(id) ON DELETE CASCADE,
        user_id   INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        PRIMARY KEY (ticket_id, user_id)
    );
    CREATE TABLE saved_views (
        id       INTEGER PRIMARY KEY,
        owner_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        name     TEXT NOT NULL,
        query    TEXT NOT NULL DEFAULT '{}',
        layout   TEXT NOT NULL DEFAULT 'list' CHECK (layout IN ('list', 'board')),
        group_by TEXT NOT NULL DEFAULT 'state',
        shared   INTEGER NOT NULL DEFAULT 0,
        created  TEXT NOT NULL
    );
    CREATE TABLE inbox (
        id         INTEGER PRIMARY KEY,
        user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        ticket_id  INTEGER NOT NULL REFERENCES tickets(id) ON DELETE CASCADE,
        kind       TEXT NOT NULL,
        actor_name TEXT NOT NULL DEFAULT '',
        detail     TEXT NOT NULL DEFAULT '{}',
        created    TEXT NOT NULL,
        read_at    TEXT
    );
    CREATE INDEX inbox_user ON inbox (user_id, read_at);
    CREATE TABLE board_ids (
        kind     TEXT NOT NULL,
        cloud_id INTEGER NOT NULL,
        local_id INTEGER NOT NULL,
        PRIMARY KEY (kind, cloud_id)
    );
";

/// Tell LosOS Repos's listeners (a repository's chat room) about an issue
/// of a repository. An issue with no repository says nothing.
pub fn announce(store: &super::db::Store, t: &Ticket, action: &str, author: &str) {
    let Some(r) = t.repo() else {
        return;
    };
    match store.repo(r.owner(), r.name()) {
        Ok(Some(repo)) => {
            super::events::issue(action, &repo, r.number(), Some(t.key()), t.title(), author);
        }
        Ok(None) => {}
        Err(e) => tracing::debug!(error = %e, "an issue event was not sent"),
    }
}
