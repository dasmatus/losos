-- 13: repositories brought over from GitHub: from where, how far that is
-- and what stopped it (`importing`).
CREATE TABLE imports (
    repo_id INTEGER PRIMARY KEY REFERENCES repos(id) ON DELETE CASCADE,
    source  TEXT NOT NULL,
    phase   TEXT NOT NULL,
    count   INTEGER NOT NULL DEFAULT 0,
    trouble TEXT,
    created TEXT NOT NULL
);
