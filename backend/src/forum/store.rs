//! Everything LosOS Forum and the blogs keep, in one SQLite file.
//!
//! One connection behind a mutex, as LosOS Repos keeps its records
//! (`forge/db.rs`): a box serves a handful of people, every statement is a
//! lookup by key or a short page of rows, and WAL makes the writes durable
//! without a server. The schema grows by appending to [`MIGRATIONS`].
//!
//! The words people write are kept as they wrote them (`body`) beside the
//! HTML the box made of them once (`html`), so a page never renders
//! Markdown on the way out and an edit renders it again.

use losos_mdx::{Flavour, Plain};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

/// Each entry runs once, in order, inside one transaction with the version
/// bump. Never edit one that has shipped; add another.
const MIGRATIONS: &[&str] = &["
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
    "];

/// The category the blogs' comments live in (`POST /api/forum/comments`).
pub const BLOG_COMMENTS: &str = "blog-comments";

/// Longest title, in characters.
pub const MAX_TITLE: usize = 200;
/// Longest post, in bytes. A post is a message, not a document.
pub const MAX_BODY: usize = 64 * 1024;
/// Longest blog article, in bytes.
pub const MAX_ARTICLE: usize = 512 * 1024;
/// Rows on one page of a list.
pub const PAGE: usize = 30;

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: String,
    /// `topics` (a board of threads) or `channel` (one live conversation).
    pub kind: String,
    pub position: i64,
    pub topics: i64,
    pub posts: i64,
    /// The newest post: its topic, author and time.
    pub last: Option<Last>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Last {
    pub topic: i64,
    pub title: String,
    pub author: String,
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Topic {
    pub id: i64,
    pub category: String,
    pub title: String,
    pub author: String,
    pub created: i64,
    pub bumped: i64,
    pub pinned: bool,
    pub locked: bool,
    pub replies: i64,
    #[serde(rename = "ref")]
    pub reference: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Post {
    pub id: i64,
    pub topic: i64,
    pub author: String,
    pub body: String,
    pub html: String,
    pub created: i64,
    pub edited: Option<i64>,
    /// For a reply from another server: the address of the note it was.
    pub remote: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Article {
    pub id: i64,
    pub author: String,
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub body: String,
    pub html: String,
    pub published: i64,
    pub updated: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Follower {
    pub actor: String,
    pub inbox: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivery {
    pub id: i64,
    pub author: String,
    pub inbox: String,
    pub body: String,
    pub attempts: i64,
}

/// The person on the other end of a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    /// In LosOS Login's `losos-admins`: may pin, lock and remove anything.
    pub admin: bool,
}

pub struct Store {
    conn: Mutex<Connection>,
}

/// Seconds since 1970, the only clock the store reads.
#[must_use]
pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// A person's words as the box shows them. Raw HTML in Markdown is allowed
/// and goes through losos-mdx's sanitizer with everything else.
pub fn render(body: &str, flavour: Flavour) -> Result<String> {
    losos_mdx::render(body, flavour, &Plain)
        .map(|r| r.html)
        .map_err(|e| Error::Invalid(format!("the text could not be read: {e:?}")))
}

/// A slug: lowercase letters, digits and single dashes, 1 to 64 long.
#[must_use]
pub fn slug_ok(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 64
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !slug.starts_with('-')
        && !slug.ends_with('-')
        && !slug.contains("--")
}

/// A slug made from a title: what is left after everything but letters and
/// digits turns into single dashes.
#[must_use]
pub fn slugify(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'á' | 'ä' | 'à' | 'â' => 'a',
            'č' | 'ç' => 'c',
            'ď' => 'd',
            'é' | 'ě' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ĺ' | 'ľ' => 'l',
            'ň' | 'ñ' => 'n',
            'ó' | 'ô' | 'ö' | 'ò' => 'o',
            'ŕ' | 'ř' => 'r',
            'š' | 'ß' => 's',
            'ť' => 't',
            'ú' | 'ů' | 'ü' | 'ù' => 'u',
            'ý' => 'y',
            'ž' => 'z',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 64 {
            break;
        }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() {
        "post".to_string()
    } else {
        out
    }
}

fn title_ok(title: &str) -> Result<String> {
    let title = title.trim();
    if title.is_empty() {
        return Err(Error::Invalid("a title is needed".into()));
    }
    if title.chars().count() > MAX_TITLE {
        return Err(Error::Invalid(format!(
            "a title is at most {MAX_TITLE} characters"
        )));
    }
    if title.chars().any(char::is_control) {
        return Err(Error::Invalid("a title is one line".into()));
    }
    Ok(title.to_string())
}

fn body_ok(body: &str, max: usize) -> Result<&str> {
    let body = body.trim();
    if body.is_empty() {
        return Err(Error::Invalid("the text is empty".into()));
    }
    if body.len() > max {
        return Err(Error::Invalid(format!("the text is over {max} bytes")));
    }
    Ok(body)
}

fn topic_row(r: &Row<'_>) -> rusqlite::Result<Topic> {
    Ok(Topic {
        id: r.get(0)?,
        category: r.get(1)?,
        title: r.get(2)?,
        author: r.get(3)?,
        created: r.get(4)?,
        bumped: r.get(5)?,
        pinned: r.get(6)?,
        locked: r.get(7)?,
        replies: r.get::<_, i64>(8)?.saturating_sub(1).max(0),
        reference: r.get(9)?,
        url: r.get(10)?,
    })
}

const TOPIC_COLUMNS: &str =
    "t.id, c.slug, t.title, t.author, t.created, t.bumped, t.pinned, t.locked,
     (SELECT COUNT(*) FROM posts p WHERE p.topic_id = t.id), t.ref, t.url";

fn post_row(r: &Row<'_>) -> rusqlite::Result<Post> {
    Ok(Post {
        id: r.get(0)?,
        topic: r.get(1)?,
        author: r.get(2)?,
        body: r.get(3)?,
        html: r.get(4)?,
        created: r.get(5)?,
        edited: r.get(6)?,
        remote: r.get(7)?,
    })
}

const POST_COLUMNS: &str = "id, topic_id, author, body, html, created, edited, remote";

fn article_row(r: &Row<'_>) -> rusqlite::Result<Article> {
    Ok(Article {
        id: r.get(0)?,
        author: r.get(1)?,
        slug: r.get(2)?,
        title: r.get(3)?,
        summary: r.get(4)?,
        body: r.get(5)?,
        html: r.get(6)?,
        published: r.get(7)?,
        updated: r.get(8)?,
    })
}

const ARTICLE_COLUMNS: &str = "id, author, slug, title, summary, body, html, published, updated";

impl Store {
    /// Opens (or makes) the file and brings its schema up to date.
    pub fn open(path: &Path) -> Result<Store> {
        let conn = Connection::open(path)?;
        Store::init(conn)
    }

    /// A store that lives only as long as the process, for tests.
    pub fn memory() -> Result<Store> {
        Store::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> Result<Store> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;",
        )?;
        let have: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        let have = usize::try_from(have).unwrap_or(0);
        for (n, sql) in MIGRATIONS.iter().enumerate().skip(have) {
            let tx = conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", i64::try_from(n + 1).unwrap_or(0))?;
            tx.commit()?;
        }
        Ok(Store {
            conn: Mutex::new(conn),
        })
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        self.conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    // ── people ───────────────────────────────────────────────────────────

    /// Remembers a person LosOS Login named, and the name they go by.
    pub fn saw(&self, name: &str, display: &str) -> Result<()> {
        self.db().execute(
            "INSERT INTO people (name, display, seen) VALUES (?1, ?2, ?3)
             ON CONFLICT (name) DO UPDATE SET display = excluded.display, seen = excluded.seen",
            params![name, display, now()],
        )?;
        Ok(())
    }

    /// Whether the forum has seen this person: a blog exists only for them.
    pub fn known(&self, name: &str) -> Result<bool> {
        Ok(self
            .db()
            .query_row("SELECT 1 FROM people WHERE name = ?1", [name], |_| Ok(()))
            .optional()?
            .is_some())
    }

    /// The name a person goes by, or their sign-in name.
    pub fn display(&self, name: &str) -> Result<String> {
        let display: Option<String> = self
            .db()
            .query_row("SELECT display FROM people WHERE name = ?1", [name], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(display
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| name.to_string()))
    }

    /// The person's ActivityPub key pair (PEM), made by `make` the first
    /// time it is asked for and kept.
    pub fn keys(
        &self,
        name: &str,
        make: impl FnOnce() -> Result<(String, String)>,
    ) -> Result<(String, String)> {
        let db = self.db();
        let have: Option<(Option<String>, Option<String>)> = db
            .query_row(
                "SELECT public_pem, private_pem FROM people WHERE name = ?1",
                [name],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match have {
            None => Err(Error::NotFound),
            Some((Some(public), Some(private))) => Ok((public, private)),
            Some(_) => {
                let (public, private) = make()?;
                db.execute(
                    "UPDATE people SET public_pem = ?2, private_pem = ?3 WHERE name = ?1",
                    params![name, public, private],
                )?;
                Ok((public, private))
            }
        }
    }

    // ── categories ───────────────────────────────────────────────────────

    pub fn categories(&self) -> Result<Vec<Category>> {
        let db = self.db();
        let mut stmt = db.prepare(
            "SELECT c.id, c.slug, c.name, c.description, c.kind, c.position,
                    (SELECT COUNT(*) FROM topics t WHERE t.category_id = c.id),
                    (SELECT COUNT(*) FROM posts p JOIN topics t ON p.topic_id = t.id WHERE t.category_id = c.id)
             FROM categories c WHERE c.hidden = 0 ORDER BY c.position, c.name",
        )?;
        let mut out: Vec<Category> = stmt
            .query_map([], |r| {
                Ok(Category {
                    id: r.get(0)?,
                    slug: r.get(1)?,
                    name: r.get(2)?,
                    description: r.get(3)?,
                    kind: r.get(4)?,
                    position: r.get(5)?,
                    topics: r.get(6)?,
                    posts: r.get(7)?,
                    last: None,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        let mut last = db.prepare(
            "SELECT t.id, t.title, p.author, p.created FROM posts p JOIN topics t ON p.topic_id = t.id
             WHERE t.category_id = ?1 ORDER BY p.id DESC LIMIT 1",
        )?;
        for c in &mut out {
            c.last = last
                .query_row([c.id], |r| {
                    Ok(Last {
                        topic: r.get(0)?,
                        title: r.get(1)?,
                        author: r.get(2)?,
                        at: r.get(3)?,
                    })
                })
                .optional()?;
        }
        Ok(out)
    }

    pub fn category(&self, slug: &str) -> Result<Category> {
        self.categories()?
            .into_iter()
            .find(|c| c.slug == slug)
            .ok_or(Error::NotFound)
    }

    /// A new category. Administrators only.
    pub fn add_category(
        &self,
        who: &Person,
        slug: &str,
        name: &str,
        description: &str,
        kind: &str,
    ) -> Result<Category> {
        if !who.admin {
            return Err(Error::Forbidden);
        }
        if !slug_ok(slug) {
            return Err(Error::Invalid(
                "a short name is lowercase letters, digits and dashes".into(),
            ));
        }
        if !matches!(kind, "topics" | "channel") {
            return Err(Error::Invalid(
                "a category holds topics or is a channel".into(),
            ));
        }
        let name = title_ok(name)?;
        let description = description.trim();
        if description.chars().count() > 500 {
            return Err(Error::Invalid(
                "a description is at most 500 characters".into(),
            ));
        }
        {
            let db = self.db();
            let position: i64 = db.query_row(
                "SELECT COALESCE(MAX(position), 0) + 1 FROM categories",
                [],
                |r| r.get(0),
            )?;
            let done = db.execute(
                "INSERT INTO categories (slug, name, description, kind, position, created)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6) ON CONFLICT (slug) DO NOTHING",
                params![slug, name, description, kind, position, now()],
            )?;
            if done == 0 {
                return Err(Error::Invalid(format!(
                    "there is already a category {slug}"
                )));
            }
        }
        self.category(slug)
    }

    // ── topics ───────────────────────────────────────────────────────────

    /// One page of a category's topics, pinned first, then the most recently
    /// answered. `page` counts from 0.
    pub fn topics(&self, category: &str, page: usize) -> Result<Vec<Topic>> {
        let db = self.db();
        let mut stmt = db.prepare(&format!(
            "SELECT {TOPIC_COLUMNS} FROM topics t JOIN categories c ON t.category_id = c.id
             WHERE c.slug = ?1 ORDER BY t.pinned DESC, t.bumped DESC, t.id DESC LIMIT ?2 OFFSET ?3"
        ))?;
        let rows = stmt
            .query_map(
                params![category, PAGE as i64, (page * PAGE) as i64],
                topic_row,
            )?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// The most recently answered topics of every board, as Discourse's
    /// Latest lists them. Channels are not topics and stay out.
    pub fn latest(&self, page: usize) -> Result<Vec<Topic>> {
        let db = self.db();
        let mut stmt = db.prepare(&format!(
            "SELECT {TOPIC_COLUMNS} FROM topics t JOIN categories c ON t.category_id = c.id
             WHERE c.kind = 'topics' AND c.hidden = 0 ORDER BY t.bumped DESC, t.id DESC LIMIT ?1 OFFSET ?2"
        ))?;
        let rows = stmt
            .query_map(params![PAGE as i64, (page * PAGE) as i64], topic_row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    pub fn topic(&self, id: i64) -> Result<Topic> {
        self.db()
            .query_row(
                &format!(
                    "SELECT {TOPIC_COLUMNS} FROM topics t JOIN categories c ON t.category_id = c.id WHERE t.id = ?1"
                ),
                [id],
                topic_row,
            )
            .optional()?
            .ok_or(Error::NotFound)
    }

    pub fn topic_by_ref(&self, reference: &str) -> Result<Option<Topic>> {
        Ok(self
            .db()
            .query_row(
                &format!(
                    "SELECT {TOPIC_COLUMNS} FROM topics t JOIN categories c ON t.category_id = c.id WHERE t.ref = ?1"
                ),
                [reference],
                topic_row,
            )
            .optional()?)
    }

    /// A new topic with its first post.
    pub fn start_topic(
        &self,
        who: &Person,
        category: &str,
        title: &str,
        body: &str,
    ) -> Result<Topic> {
        self.start_topic_with(who, category, title, body, None, None)
    }

    /// A new topic, tied to `reference` (a blog post's `blog:<name>/<slug>`)
    /// and `url` when it is the conversation under something else.
    pub fn start_topic_with(
        &self,
        who: &Person,
        category: &str,
        title: &str,
        body: &str,
        reference: Option<&str>,
        url: Option<&str>,
    ) -> Result<Topic> {
        let title = title_ok(title)?;
        let body = body_ok(body, MAX_BODY)?;
        let html = render(body, Flavour::Md)?;
        let id = {
            let mut db = self.db();
            let (category_id, kind): (i64, String) = db
                .query_row(
                    "SELECT id, kind FROM categories WHERE slug = ?1",
                    [category],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?
                .ok_or(Error::NotFound)?;
            if kind != "topics" {
                return Err(Error::Invalid(
                    "a channel has no topics; write in it".into(),
                ));
            }
            if category == "announcements" && !who.admin {
                return Err(Error::Forbidden);
            }
            let tx = db.transaction()?;
            let at = now();
            tx.execute(
                "INSERT INTO topics (category_id, title, author, created, bumped, ref, url)
                 VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)",
                params![category_id, title, who.name, at, reference, url],
            )?;
            let id = tx.last_insert_rowid();
            tx.execute(
                "INSERT INTO posts (topic_id, author, body, html, created) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, who.name, body, html, at],
            )?;
            tx.commit()?;
            id
        };
        self.topic(id)
    }

    /// Pins or unpins, locks or unlocks a topic. Administrators only.
    pub fn moderate(
        &self,
        who: &Person,
        topic: i64,
        pinned: Option<bool>,
        locked: Option<bool>,
    ) -> Result<Topic> {
        if !who.admin {
            return Err(Error::Forbidden);
        }
        self.topic(topic)?;
        let db = self.db();
        if let Some(p) = pinned {
            db.execute(
                "UPDATE topics SET pinned = ?2 WHERE id = ?1",
                params![topic, p],
            )?;
        }
        if let Some(l) = locked {
            db.execute(
                "UPDATE topics SET locked = ?2 WHERE id = ?1",
                params![topic, l],
            )?;
        }
        drop(db);
        self.topic(topic)
    }

    /// Removes a topic and everything in it: its author while nobody else
    /// has answered, an administrator always.
    pub fn delete_topic(&self, who: &Person, topic: i64) -> Result<String> {
        let t = self.topic(topic)?;
        if !who.admin && !(t.author == who.name && t.replies == 0) {
            return Err(Error::Forbidden);
        }
        self.db()
            .execute("DELETE FROM topics WHERE id = ?1", [topic])?;
        Ok(t.category)
    }

    // ── posts ────────────────────────────────────────────────────────────

    /// A topic's posts in order, a page at a time.
    pub fn posts(&self, topic: i64, page: usize) -> Result<Vec<Post>> {
        let db = self.db();
        let mut stmt = db.prepare(&format!(
            "SELECT {POST_COLUMNS} FROM posts WHERE topic_id = ?1 ORDER BY id LIMIT ?2 OFFSET ?3"
        ))?;
        let rows = stmt
            .query_map(params![topic, PAGE as i64, (page * PAGE) as i64], post_row)?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    pub fn post(&self, id: i64) -> Result<Post> {
        self.db()
            .query_row(
                &format!("SELECT {POST_COLUMNS} FROM posts WHERE id = ?1"),
                [id],
                post_row,
            )
            .optional()?
            .ok_or(Error::NotFound)
    }

    /// A reply at the end of a topic, which moves the topic to the top.
    pub fn reply(&self, who: &Person, topic: i64, body: &str) -> Result<Post> {
        self.reply_as(who, topic, body, None)
    }

    /// A reply, from another server when `remote` names the note it was.
    /// Such a reply is kept once however often it arrives.
    pub fn reply_as(
        &self,
        who: &Person,
        topic: i64,
        body: &str,
        remote: Option<&str>,
    ) -> Result<Post> {
        let body = body_ok(body, MAX_BODY)?;
        let html = render(body, Flavour::Md)?;
        let t = self.topic(topic)?;
        if t.locked && !who.admin {
            return Err(Error::Invalid("this topic is locked".into()));
        }
        let id = {
            let mut db = self.db();
            if let Some(remote) = remote {
                let have: Option<i64> = db
                    .query_row("SELECT id FROM posts WHERE remote = ?1", [remote], |r| {
                        r.get(0)
                    })
                    .optional()?;
                if let Some(id) = have {
                    drop(db);
                    return self.post(id);
                }
            }
            let tx = db.transaction()?;
            let at = now();
            tx.execute(
                "INSERT INTO posts (topic_id, author, body, html, created, remote) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![topic, who.name, body, html, at, remote],
            )?;
            let id = tx.last_insert_rowid();
            tx.execute(
                "UPDATE topics SET bumped = ?2 WHERE id = ?1",
                params![topic, at],
            )?;
            tx.commit()?;
            id
        };
        self.post(id)
    }

    /// A channel's message: a reply in the one topic the channel keeps.
    pub fn say(&self, who: &Person, channel: &str, body: &str) -> Result<Post> {
        let topic = self.channel_topic(channel)?;
        self.reply(who, topic, body)
    }

    /// The topic a channel's messages are in, made the first time.
    pub fn channel_topic(&self, channel: &str) -> Result<i64> {
        let reference = format!("channel:{channel}");
        let db = self.db();
        let (category_id, kind, name): (i64, String, String) = db
            .query_row(
                "SELECT id, kind, name FROM categories WHERE slug = ?1",
                [channel],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?
            .ok_or(Error::NotFound)?;
        if kind != "channel" {
            return Err(Error::NotFound);
        }
        let have: Option<i64> = db
            .query_row("SELECT id FROM topics WHERE ref = ?1", [&reference], |r| {
                r.get(0)
            })
            .optional()?;
        if let Some(id) = have {
            return Ok(id);
        }
        let at = now();
        db.execute(
            "INSERT INTO topics (category_id, title, author, created, bumped, ref) VALUES (?1, ?2, '', ?3, ?3, ?4)",
            params![category_id, name, at, reference],
        )?;
        Ok(db.last_insert_rowid())
    }

    /// A channel's newest messages, oldest first, after `after` when given.
    pub fn messages(&self, channel: &str, after: Option<i64>, limit: usize) -> Result<Vec<Post>> {
        let topic = self.channel_topic(channel)?;
        let db = self.db();
        let mut stmt = db.prepare(&format!(
            "SELECT {POST_COLUMNS} FROM posts WHERE topic_id = ?1 AND id > ?2 ORDER BY id DESC LIMIT ?3"
        ))?;
        let mut rows: Vec<Post> = stmt
            .query_map(params![topic, after.unwrap_or(0), limit as i64], post_row)?
            .collect::<rusqlite::Result<_>>()?;
        rows.reverse();
        Ok(rows)
    }

    /// Changes a post's words: its author's, or an administrator's.
    pub fn edit(&self, who: &Person, post: i64, body: &str) -> Result<Post> {
        let p = self.post(post)?;
        if p.author != who.name && !who.admin {
            return Err(Error::Forbidden);
        }
        if p.remote.is_some() {
            return Err(Error::Invalid(
                "a reply from another server cannot be edited here".into(),
            ));
        }
        let body = body_ok(body, MAX_BODY)?;
        let html = render(body, Flavour::Md)?;
        self.db().execute(
            "UPDATE posts SET body = ?2, html = ?3, edited = ?4 WHERE id = ?1",
            params![post, body, html, now()],
        )?;
        self.post(post)
    }

    /// Removes a post: its author's, or an administrator's. The first post
    /// of a topic is the topic, so that removes the topic.
    pub fn delete_post(&self, who: &Person, post: i64) -> Result<i64> {
        let p = self.post(post)?;
        if p.author != who.name && !who.admin {
            return Err(Error::Forbidden);
        }
        let first: i64 = self.db().query_row(
            "SELECT MIN(id) FROM posts WHERE topic_id = ?1",
            [p.topic],
            |r| r.get(0),
        )?;
        let topic = self.topic(p.topic)?;
        if first == post
            && topic
                .reference
                .as_deref()
                .is_none_or(|r| !r.starts_with("channel:"))
        {
            self.delete_topic(
                &Person {
                    name: who.name.clone(),
                    admin: true,
                },
                p.topic,
            )?;
        } else {
            self.db()
                .execute("DELETE FROM posts WHERE id = ?1", [post])?;
        }
        Ok(p.topic)
    }

    /// Removes a reply that came from another server, when the server that
    /// sent it says its author deleted it. Only that author's note goes;
    /// an unknown note is not an error.
    pub fn delete_remote(&self, note: &str, actor: &str) -> Result<()> {
        let Some(owner) = actor.split('/').nth(2).filter(|h| !h.is_empty()) else {
            return Err(Error::Invalid("the actor is not an address".into()));
        };
        let host = note.split('/').nth(2).unwrap_or_default();
        if !host.eq_ignore_ascii_case(owner) {
            return Err(Error::Forbidden);
        }
        let db = self.db();
        db.execute("DELETE FROM posts WHERE remote = ?1", [note])?;
        // A conversation that note started and nobody answered goes too.
        db.execute(
            "DELETE FROM topics WHERE NOT EXISTS (SELECT 1 FROM posts WHERE posts.topic_id = topics.id)",
            [],
        )?;
        Ok(())
    }

    // ── blog comments (the Forum side of a blog post) ────────────────────

    /// The conversation under `reference`, started by `who` with `body`
    /// the first time, answered after that.
    pub fn comment(
        &self,
        who: &Person,
        reference: &str,
        title: &str,
        url: &str,
        body: &str,
        remote: Option<&str>,
    ) -> Result<(Topic, Post)> {
        if reference.is_empty() || reference.len() > 300 || reference.chars().any(char::is_control)
        {
            return Err(Error::Invalid(
                "ref is one line of at most 300 bytes".into(),
            ));
        }
        match self.topic_by_ref(reference)? {
            Some(t) => {
                let post = self.reply_as(who, t.id, body, remote)?;
                Ok((self.topic(t.id)?, post))
            }
            None => {
                let t = self.start_topic_with(
                    who,
                    BLOG_COMMENTS,
                    title,
                    body,
                    Some(reference),
                    Some(url),
                )?;
                if let Some(remote) = remote {
                    self.db().execute(
                        "UPDATE posts SET remote = ?2 WHERE topic_id = ?1",
                        params![t.id, remote],
                    )?;
                }
                let post = self
                    .posts(t.id, 0)?
                    .into_iter()
                    .next()
                    .ok_or(Error::NotFound)?;
                Ok((t, post))
            }
        }
    }

    // ── articles (the blogs) ─────────────────────────────────────────────

    /// The people with a blog post, newest post first.
    pub fn bloggers(&self) -> Result<Vec<(String, i64, i64)>> {
        let db = self.db();
        let mut stmt = db.prepare(
            "SELECT author, COUNT(*), MAX(published) FROM articles GROUP BY author ORDER BY MAX(published) DESC",
        )?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    pub fn articles(&self, author: &str, page: usize) -> Result<Vec<Article>> {
        let db = self.db();
        let mut stmt = db.prepare(&format!(
            "SELECT {ARTICLE_COLUMNS} FROM articles WHERE author = ?1 ORDER BY published DESC, id DESC LIMIT ?2 OFFSET ?3"
        ))?;
        let rows = stmt
            .query_map(
                params![author, PAGE as i64, (page * PAGE) as i64],
                article_row,
            )?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    pub fn article_count(&self, author: &str) -> Result<i64> {
        Ok(self.db().query_row(
            "SELECT COUNT(*) FROM articles WHERE author = ?1",
            [author],
            |r| r.get(0),
        )?)
    }

    pub fn article(&self, author: &str, slug: &str) -> Result<Article> {
        self.db()
            .query_row(
                &format!("SELECT {ARTICLE_COLUMNS} FROM articles WHERE author = ?1 AND slug = ?2"),
                params![author, slug],
                article_row,
            )
            .optional()?
            .ok_or(Error::NotFound)
    }

    /// Publishes a post on `who`'s own blog, or rewrites it when `slug`
    /// names one already there. Blog posts are MDX, as every LosOS page.
    pub fn publish(
        &self,
        who: &Person,
        slug: Option<&str>,
        title: &str,
        summary: &str,
        body: &str,
    ) -> Result<(Article, bool)> {
        let title = title_ok(title)?;
        let body = body_ok(body, MAX_ARTICLE)?;
        let summary = summary.trim();
        if summary.chars().count() > 500 || summary.chars().any(|c| c.is_control() && c != '\n') {
            return Err(Error::Invalid("a summary is at most 500 characters".into()));
        }
        let html = render(body, Flavour::Mdx)?;
        let slug = match slug.filter(|s| !s.is_empty()) {
            Some(s) if slug_ok(s) => s.to_string(),
            Some(_) => {
                return Err(Error::Invalid(
                    "an address is lowercase letters, digits and dashes".into(),
                ))
            }
            None => self.free_slug(&who.name, &slugify(&title))?,
        };
        let at = now();
        let fresh = {
            let db = self.db();
            let updated = db.execute(
                "UPDATE articles SET title = ?3, summary = ?4, body = ?5, html = ?6, updated = ?7
                 WHERE author = ?1 AND slug = ?2",
                params![who.name, slug, title, summary, body, html, at],
            )?;
            if updated == 0 {
                db.execute(
                    "INSERT INTO articles (author, slug, title, summary, body, html, published)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![who.name, slug, title, summary, body, html, at],
                )?;
            }
            updated == 0
        };
        Ok((self.article(&who.name, &slug)?, fresh))
    }

    fn free_slug(&self, author: &str, base: &str) -> Result<String> {
        let db = self.db();
        for n in 1..1000 {
            let slug = if n == 1 {
                base.to_string()
            } else {
                format!("{base}-{n}")
            };
            let taken: Option<i64> = db
                .query_row(
                    "SELECT id FROM articles WHERE author = ?1 AND slug = ?2",
                    params![author, slug],
                    |r| r.get(0),
                )
                .optional()?;
            if taken.is_none() {
                return Ok(slug);
            }
        }
        Err(Error::Invalid("pick an address for this post".into()))
    }

    /// Takes a blog post down: its author's, or an administrator's.
    pub fn unpublish(&self, who: &Person, author: &str, slug: &str) -> Result<Article> {
        if author != who.name && !who.admin {
            return Err(Error::Forbidden);
        }
        let a = self.article(author, slug)?;
        self.db()
            .execute("DELETE FROM articles WHERE id = ?1", [a.id])?;
        Ok(a)
    }

    // ── ActivityPub followers and deliveries ─────────────────────────────

    pub fn follow(&self, author: &str, actor: &str, inbox: &str) -> Result<()> {
        self.db().execute(
            "INSERT INTO followers (author, actor, inbox, created) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (author, actor) DO UPDATE SET inbox = excluded.inbox",
            params![author, actor, inbox, now()],
        )?;
        Ok(())
    }

    pub fn unfollow(&self, author: &str, actor: &str) -> Result<()> {
        self.db().execute(
            "DELETE FROM followers WHERE author = ?1 AND actor = ?2",
            params![author, actor],
        )?;
        Ok(())
    }

    pub fn followers(&self, author: &str) -> Result<Vec<Follower>> {
        let db = self.db();
        let mut stmt =
            db.prepare("SELECT actor, inbox FROM followers WHERE author = ?1 ORDER BY created")?;
        let rows = stmt
            .query_map([author], |r| {
                Ok(Follower {
                    actor: r.get(0)?,
                    inbox: r.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// Queues `body` for each inbox, once per inbox.
    pub fn queue(&self, author: &str, inboxes: &[String], body: &str) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let mut seen = std::collections::BTreeSet::new();
        for inbox in inboxes {
            if seen.insert(inbox) {
                tx.execute(
                    "INSERT INTO deliveries (author, inbox, body, due) VALUES (?1, ?2, ?3, ?4)",
                    params![author, inbox, body, now()],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// The deliveries whose time has come.
    pub fn due(&self, limit: usize) -> Result<Vec<Delivery>> {
        let db = self.db();
        let mut stmt = db.prepare(
            "SELECT id, author, inbox, body, attempts FROM deliveries WHERE due <= ?1 ORDER BY due LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![now(), limit as i64], |r| {
                Ok(Delivery {
                    id: r.get(0)?,
                    author: r.get(1)?,
                    inbox: r.get(2)?,
                    body: r.get(3)?,
                    attempts: r.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// A delivery that arrived, or that has been tried long enough.
    pub fn delivered(&self, id: i64) -> Result<()> {
        self.db()
            .execute("DELETE FROM deliveries WHERE id = ?1", [id])?;
        Ok(())
    }

    /// A delivery that did not arrive: tried again later, a little later
    /// each time, and dropped after about two days of tries.
    pub fn retry(&self, id: i64, attempts: i64) -> Result<()> {
        if attempts >= 12 {
            return self.delivered(id);
        }
        let wait = 60_i64 << attempts.clamp(0, 11);
        self.db().execute(
            "UPDATE deliveries SET attempts = ?2, due = ?3 WHERE id = ?1",
            params![id, attempts + 1, now() + wait.min(12 * 3600)],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eva() -> Person {
        Person {
            name: "eva".into(),
            admin: false,
        }
    }
    fn owner() -> Person {
        Person {
            name: "matus".into(),
            admin: true,
        }
    }

    #[test]
    fn a_new_forum_has_its_boards_and_a_channel() {
        let s = Store::memory().unwrap();
        let slugs: Vec<_> = s
            .categories()
            .unwrap()
            .into_iter()
            .map(|c| (c.slug, c.kind))
            .collect();
        assert_eq!(
            slugs,
            [
                ("general".to_string(), "topics".to_string()),
                ("announcements".into(), "topics".into()),
                ("lounge".into(), "channel".into()),
                ("blog-comments".into(), "topics".into()),
            ]
        );
    }

    #[test]
    fn a_reply_bumps_its_topic_and_counts() {
        let s = Store::memory().unwrap();
        let a = s
            .start_topic(&eva(), "general", "First", "Hello **there**")
            .unwrap();
        let b = s.start_topic(&eva(), "general", "Second", "Hi").unwrap();
        assert_eq!(s.topics("general", 0).unwrap()[0].id, b.id);
        s.db().execute("UPDATE topics SET bumped = 0", []).unwrap();
        s.reply(&owner(), a.id, "Answer").unwrap();
        let list = s.topics("general", 0).unwrap();
        assert_eq!(list[0].id, a.id);
        assert_eq!(list[0].replies, 1);
        let posts = s.posts(a.id, 0).unwrap();
        assert!(
            posts[0].html.contains("<strong>there</strong>"),
            "{}",
            posts[0].html
        );
        let general = s.category("general").unwrap();
        assert_eq!((general.topics, general.posts), (2, 3));
        assert_eq!(general.last.unwrap().author, "matus");
    }

    #[test]
    fn markup_is_sanitized() {
        let s = Store::memory().unwrap();
        let t = s
            .start_topic(
                &eva(),
                "general",
                "x",
                "<script>alert(1)</script><img src=x onerror=alert(1)>",
            )
            .unwrap();
        let html = &s.posts(t.id, 0).unwrap()[0].html;
        assert!(!html.contains("<script"), "{html}");
        assert!(!html.contains("onerror"), "{html}");
    }

    #[test]
    fn only_the_author_or_an_admin_changes_a_post() {
        let s = Store::memory().unwrap();
        let t = s.start_topic(&eva(), "general", "x", "mine").unwrap();
        let p = s.posts(t.id, 0).unwrap()[0].id;
        let other = Person {
            name: "jan".into(),
            admin: false,
        };
        assert_eq!(s.edit(&other, p, "theirs"), Err(Error::Forbidden));
        assert!(s.edit(&eva(), p, "still mine").unwrap().edited.is_some());
        assert_eq!(s.delete_topic(&other, t.id), Err(Error::Forbidden));
        s.reply(&other, t.id, "answer").unwrap();
        // Answered: the author can no longer take the whole thread away.
        assert_eq!(s.delete_topic(&eva(), t.id), Err(Error::Forbidden));
        assert_eq!(s.delete_topic(&owner(), t.id).unwrap(), "general");
        assert_eq!(s.topic(t.id), Err(Error::NotFound));
    }

    #[test]
    fn locked_topics_and_announcements() {
        let s = Store::memory().unwrap();
        assert_eq!(
            s.start_topic(&eva(), "announcements", "x", "y"),
            Err(Error::Forbidden)
        );
        let t = s
            .start_topic(&owner(), "announcements", "News", "y")
            .unwrap();
        assert_eq!(
            s.moderate(&eva(), t.id, Some(true), None),
            Err(Error::Forbidden)
        );
        let t = s.moderate(&owner(), t.id, Some(true), Some(true)).unwrap();
        assert!(t.pinned && t.locked);
        assert!(matches!(
            s.reply(&eva(), t.id, "no"),
            Err(Error::Invalid(_))
        ));
        s.reply(&owner(), t.id, "still can").unwrap();
    }

    #[test]
    fn a_channel_keeps_its_messages_in_order() {
        let s = Store::memory().unwrap();
        assert!(matches!(
            s.start_topic(&eva(), "lounge", "x", "y"),
            Err(Error::Invalid(_))
        ));
        let a = s.say(&eva(), "lounge", "one").unwrap();
        let b = s.say(&owner(), "lounge", "two").unwrap();
        let all = s.messages("lounge", None, 50).unwrap();
        assert_eq!(all.iter().map(|p| p.id).collect::<Vec<_>>(), [a.id, b.id]);
        assert_eq!(s.messages("lounge", Some(a.id), 50).unwrap()[0].id, b.id);
        // Removing the first message keeps the channel.
        s.delete_post(&eva(), a.id).unwrap();
        assert_eq!(s.messages("lounge", None, 50).unwrap().len(), 1);
        assert!(
            s.latest(0).unwrap().is_empty(),
            "channels are not in Latest"
        );
    }

    #[test]
    fn comments_open_one_topic_per_reference() {
        let s = Store::memory().unwrap();
        let (t, first) = s
            .comment(
                &eva(),
                "blog:matus/hello",
                "Hello",
                "https://box/blog/matus/hello",
                "Nice",
                None,
            )
            .unwrap();
        assert_eq!(t.category, BLOG_COMMENTS);
        let (t2, second) = s
            .comment(&owner(), "blog:matus/hello", "ignored", "", "Thanks", None)
            .unwrap();
        assert_eq!(t.id, t2.id);
        assert_ne!(first.id, second.id);
        assert_eq!(t2.url.as_deref(), Some("https://box/blog/matus/hello"));
        // A reply from another server arrives once, however often it is sent.
        let remote = Person {
            name: "@ana@social.example".into(),
            admin: false,
        };
        let (_, r1) = s
            .comment(
                &remote,
                "blog:matus/hello",
                "",
                "",
                "Hi",
                Some("https://social.example/n/1"),
            )
            .unwrap();
        let (_, r2) = s
            .comment(
                &remote,
                "blog:matus/hello",
                "",
                "",
                "Hi",
                Some("https://social.example/n/1"),
            )
            .unwrap();
        assert_eq!(r1.id, r2.id);
    }

    #[test]
    fn publishing_picks_a_free_address_and_rewrites_in_place() {
        let s = Store::memory().unwrap();
        let (a, fresh) = s
            .publish(&eva(), None, "Hello, světe!", "", "# Hi")
            .unwrap();
        assert!(fresh);
        assert_eq!(a.slug, "hello-svete");
        let (b, _) = s.publish(&eva(), None, "Hello světe", "", "again").unwrap();
        assert_eq!(b.slug, "hello-svete-2");
        let (c, fresh) = s
            .publish(&eva(), Some("hello-svete"), "Hello", "short", "changed")
            .unwrap();
        assert!(!fresh);
        assert_eq!((c.id, c.summary.as_str()), (a.id, "short"));
        assert!(c.updated.is_some());
        assert_eq!(s.article_count("eva").unwrap(), 2);
        assert!(matches!(
            s.publish(&eva(), Some("Bad Slug"), "x", "", "y"),
            Err(Error::Invalid(_))
        ));
        assert_eq!(
            s.unpublish(&owner(), "eva", "hello-svete-2").unwrap().id,
            b.id
        );
        assert_eq!(s.bloggers().unwrap()[0].0, "eva");
    }

    #[test]
    fn deliveries_back_off_and_give_up() {
        let s = Store::memory().unwrap();
        s.queue(
            "eva",
            &[
                "https://a/inbox".into(),
                "https://a/inbox".into(),
                "https://b/inbox".into(),
            ],
            "{}",
        )
        .unwrap();
        let due = s.due(10).unwrap();
        assert_eq!(due.len(), 2, "one per inbox");
        s.retry(due[0].id, 0).unwrap();
        assert_eq!(s.due(10).unwrap().len(), 1);
        s.retry(due[1].id, 12).unwrap();
        assert!(s.due(10).unwrap().is_empty());
    }

    #[test]
    fn slugs() {
        assert!(slug_ok("a-b-1"));
        assert!(!slug_ok("-a") && !slug_ok("a--b") && !slug_ok("A") && !slug_ok(""));
        assert_eq!(slugify("  Čo je nové? Všetko!  "), "co-je-nove-vsetko");
        assert_eq!(slugify("!!!"), "post");
    }

    #[test]
    fn keys_are_made_once() {
        let s = Store::memory().unwrap();
        assert_eq!(
            s.keys("eva", || Ok(("p".into(), "k".into()))),
            Err(Error::NotFound)
        );
        s.saw("eva", "Eva").unwrap();
        assert_eq!(
            s.keys("eva", || Ok(("p".into(), "k".into()))).unwrap().0,
            "p"
        );
        assert_eq!(
            s.keys("eva", || Ok(("q".into(), "l".into()))).unwrap().0,
            "p"
        );
        assert_eq!(s.display("eva").unwrap(), "Eva");
        assert_eq!(s.display("nobody").unwrap(), "nobody");
    }
}
