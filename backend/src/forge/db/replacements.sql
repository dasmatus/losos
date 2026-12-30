-- The pull requests one says it replaces, and who wrote that: what they may
-- close is what closes when it merges.
CREATE TABLE pull_replacements (
    pull_id     INTEGER NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    replaced_id INTEGER NOT NULL REFERENCES issues(id) ON DELETE CASCADE,
    said_by     INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    PRIMARY KEY (pull_id, replaced_id)
);
