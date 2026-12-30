-- 12: drafts, when a comment was last changed, and the pull requests that
-- merge by themselves (`auto_merges`).
ALTER TABLE issues ADD COLUMN draft INTEGER NOT NULL DEFAULT 0;
ALTER TABLE issue_comments ADD COLUMN edited TEXT;
ALTER TABLE review_comments ADD COLUMN edited TEXT;
CREATE TABLE auto_merges (
    issue_id      INTEGER PRIMARY KEY REFERENCES issues(id) ON DELETE CASCADE,
    user_id       INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    style         TEXT NOT NULL,
    delete_branch INTEGER NOT NULL DEFAULT 0,
    head_sha      TEXT NOT NULL,
    had_checks    INTEGER NOT NULL DEFAULT 0,
    created       TEXT NOT NULL
);
