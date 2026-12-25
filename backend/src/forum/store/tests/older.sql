-- The Forum's file as a build that used SQLite made and filled it.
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
    ('general', 'General', 'Anything that has no better place.', 'topics', 0, 1790000000),
    ('announcements', 'Announcements', 'News from the people who run this box.', 'topics', 1, 1790000000),
    ('lounge', 'Lounge', 'A channel to talk in, live.', 'channel', 2, 1790000000),
    ('blog-comments', 'Blog comments', 'The conversation under each blog post.', 'topics', 9, 1790000000);
ALTER TABLE posts ADD COLUMN remote_actor TEXT;
PRAGMA user_version = 2;
INSERT INTO people (name, display, public_pem, private_pem, seen) VALUES
    ('matus', 'Matus', 'the public key', 'the private key', 1790000100),
    ('eva', 'Eva Nová', NULL, NULL, 1790000200);
INSERT INTO topics (id, category_id, title, author, created, bumped, pinned) VALUES
    (41, 1, 'Printer on the LAN', 'eva', 1790000300, 1790000400, 1);
INSERT INTO topics (id, category_id, title, author, created, bumped, ref, url) VALUES
    (42, 4, 'Hello', 'matus', 1790000500, 1790000600, 'blog:matus/hello', '/blog/matus/hello');
INSERT INTO posts (id, topic_id, author, body, html, created, edited) VALUES
    (71, 41, 'eva', 'Does **anyone** share one?', '<p>Does <strong>anyone</strong> share one?</p>', 1790000300, 1790000350),
    (72, 41, 'matus', 'Yes, in the hall.', '<p>Yes, in the hall.</p>', 1790000400, NULL);
INSERT INTO posts (id, topic_id, author, body, html, created, remote, remote_actor) VALUES
    (73, 42, 'zoe@social.test', 'Nice', '<p>Nice</p>', 1790000600, 'https://social.test/n/1', 'https://social.test/users/zoe');
INSERT INTO articles (id, author, slug, title, body, html, published) VALUES
    (5, 'matus', 'hello', 'Hello', 'First post.', '<p>First post.</p>', 1790000500);
INSERT INTO followers (author, actor, inbox, created) VALUES
    ('matus', 'https://social.test/users/zoe', 'https://social.test/inbox', 1790000550);
INSERT INTO deliveries (id, author, inbox, body, attempts, due) VALUES
    (9, 'matus', 'https://social.test/inbox', '{"type":"Create"}', 2, 1790000700);
