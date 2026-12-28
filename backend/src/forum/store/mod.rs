//! Everything LosOS Forum and the blogs keep, in one file of tables on
//! Turso's engine (`losos-db`) behind a mutex. The schema grows by adding a
//! [`Migration`]. Words are kept as written (`body`) beside the HTML made
//! of them once (`html`), so pages never render Markdown on the way out.

use losos_db::{params, Connection, OptionalExtension, Row};
use losos_mdx::{Flavour, Plain};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

/// Each step runs once, in order, inside one transaction with the version
/// bump. Never edit one that has shipped; add another.
#[derive(Clone, Copy)]
pub(super) enum Migration {
    First,
    /// Who sent each federated reply, so only they can delete it.
    RemoteActor,
}

impl Migration {
    pub(super) fn all() -> [Migration; 2] {
        [Migration::First, Migration::RemoteActor]
    }

    pub(super) fn sql(self) -> &'static str {
        match self {
            Migration::First => {
                "
    CREATE TABLE categories (
        id          INTEGER PRIMARY KEY,
        slug        TEXT NOT NULL UNIQUE,
        name        TEXT NOT NULL,
        description TEXT NOT NULL DEFAULT '',
        kind        TEXT NOT NULL CHECK (kind IN ('topics', 'channel')),
        position    INTEGER NOT NULL DEFAULT 0,
        hidden      INTEGER NOT NULL DEFAULT 0,
        created     INTEGER NOT NULL
    );
    CREATE TABLE topics (
        id          INTEGER PRIMARY KEY,
        category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
        title       TEXT NOT NULL,
        author      TEXT NOT NULL,
        created     INTEGER NOT NULL,
        bumped      INTEGER NOT NULL,
        pinned      INTEGER NOT NULL DEFAULT 0,
        locked      INTEGER NOT NULL DEFAULT 0,
        ref         TEXT UNIQUE,
        url         TEXT
    );
    CREATE INDEX topics_by_category ON topics (category_id, pinned DESC, bumped DESC);
    CREATE INDEX topics_by_bump ON topics (bumped DESC);
    CREATE TABLE posts (
        id       INTEGER PRIMARY KEY,
        topic_id INTEGER NOT NULL REFERENCES topics(id) ON DELETE CASCADE,
        author   TEXT NOT NULL,
        body     TEXT NOT NULL,
        html     TEXT NOT NULL,
        created  INTEGER NOT NULL,
        edited   INTEGER,
        remote   TEXT UNIQUE
    );
    CREATE INDEX posts_by_topic ON posts (topic_id, id);
    CREATE TABLE people (
        name        TEXT PRIMARY KEY,
        display     TEXT NOT NULL DEFAULT '',
        public_pem  TEXT,
        private_pem TEXT,
        seen        INTEGER NOT NULL
    );
    CREATE TABLE articles (
        id        INTEGER PRIMARY KEY,
        author    TEXT NOT NULL,
        slug      TEXT NOT NULL,
        title     TEXT NOT NULL,
        summary   TEXT NOT NULL DEFAULT '',
        body      TEXT NOT NULL,
        html      TEXT NOT NULL,
        published INTEGER NOT NULL,
        updated   INTEGER,
        UNIQUE (author, slug)
    );
    CREATE INDEX articles_by_author ON articles (author, published DESC);
    CREATE TABLE followers (
        author  TEXT NOT NULL,
        actor   TEXT NOT NULL,
        inbox   TEXT NOT NULL,
        created INTEGER NOT NULL,
        PRIMARY KEY (author, actor)
    );
    CREATE TABLE deliveries (
        id       INTEGER PRIMARY KEY,
        author   TEXT NOT NULL,
        inbox    TEXT NOT NULL,
        body     TEXT NOT NULL,
        attempts INTEGER NOT NULL DEFAULT 0,
        due      INTEGER NOT NULL
    );
    INSERT INTO categories (slug, name, description, kind, position, created) VALUES
        ('general', 'General', 'Anything that has no better place.', 'topics', 0, strftime('%s','now')),
        ('announcements', 'Announcements', 'News from the people who run this box.', 'topics', 1, strftime('%s','now')),
        ('lounge', 'Lounge', 'A channel to talk in, live.', 'channel', 2, strftime('%s','now'));
    INSERT INTO categories (slug, name, description, kind, position, hidden, created) VALUES
        ('blog-comments', 'Blog comments', 'The conversation under each blog post.', 'topics', 9, 0, strftime('%s','now'));
    "
            }
            Migration::RemoteActor => "ALTER TABLE posts ADD COLUMN remote_actor TEXT;",
        }
    }
}

mod articles;
mod categories;
mod deliveries;
mod edits;
mod open;
mod person;
mod posts;
mod text;
mod topics;
mod types;
pub use losos_forum_core::error::{Error, Result};
pub use losos_forum_core::limits::{Builtin, Limit};
pub use text::*;
pub use types::*;

#[cfg(test)]
mod tests;
