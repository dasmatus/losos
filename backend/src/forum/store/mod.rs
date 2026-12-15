//! Everything LosOS Forum and the blogs keep, in one SQLite file.
//!
//! One connection behind a mutex, as LosOS Repos keeps its records
//! (`forge/db.rs`): a box serves a handful of people, every statement is a
//! lookup by key or a short page of rows, and WAL makes the writes durable
//! without a server. The schema grows by adding a [`Migration`].
//!
//! The words people write are kept as they wrote them (`body`) beside the
//! HTML the box made of them once (`html`), so a page never renders
//! Markdown on the way out and an edit renders it again.

use losos_mdx::{Flavour, Plain};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

/// Each step runs once, in order, inside one transaction with the version
/// bump. Never edit one that has shipped; add another.
#[derive(Clone, Copy)]
pub(super) enum Migration {
    First,
}

impl Migration {
    pub(super) fn all() -> [Migration; 1] {
        [Migration::First]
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
        }
    }
}

/// A category the box makes itself, found by its slug.
#[derive(Clone, Copy)]
pub enum Builtin {
    /// Where the blogs' comments live (`POST /api/forum/comments`).
    BlogComments,
}

impl Builtin {
    pub fn slug(self) -> &'static str {
        match self {
            Builtin::BlogComments => "blog-comments",
        }
    }
}

/// How much the store takes in one piece.
#[derive(Clone, Copy)]
pub enum Limit {
    /// A title, in characters.
    Title,
    /// A post, in bytes. A post is a message, not a document.
    Body,
    /// A blog article, in bytes.
    Article,
    /// Rows on one page of a list.
    Page,
}

impl Limit {
    pub fn size(self) -> usize {
        match self {
            Limit::Title => 200,
            Limit::Body => 64 * 1024,
            Limit::Article => 512 * 1024,
            Limit::Page => 30,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The request is wrong; the text says how.
    Invalid(String),
    NotFound,
    /// The person may not do that.
    Forbidden,
    /// Something else, logged and shown as a failure.
    Store(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Invalid(m) | Error::Store(m) => f.write_str(m),
            Error::NotFound => f.write_str("not found"),
            Error::Forbidden => f.write_str("not allowed"),
        }
    }
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Store(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

mod articles;
mod categories;
mod deliveries;
mod edits;
mod open;
mod posts;
mod text;
mod topics;
mod types;
pub use text::*;
pub use types::*;

#[cfg(test)]
mod tests;
