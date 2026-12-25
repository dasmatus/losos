-- Mesh CI's file as a build that used SQLite made and filled it.
CREATE TABLE runs (
    id            INTEGER PRIMARY KEY,
    owner         TEXT NOT NULL,
    repo          TEXT NOT NULL,
    private       INTEGER NOT NULL,
    workflow_file TEXT NOT NULL,
    workflow_name TEXT NOT NULL,
    workflow_text TEXT NOT NULL,
    number        INTEGER NOT NULL,
    event         TEXT NOT NULL,
    event_json    TEXT NOT NULL,
    sha           TEXT NOT NULL,
    git_ref       TEXT NOT NULL,
    title         TEXT NOT NULL,
    actor         TEXT NOT NULL,
    state         TEXT NOT NULL,
    message       TEXT NOT NULL DEFAULT '',
    created       INTEGER NOT NULL,
    started       INTEGER,
    finished      INTEGER
);
CREATE INDEX runs_repo ON runs (owner, repo, id);
CREATE INDEX runs_state ON runs (state);
CREATE TABLE jobs (
    id                INTEGER PRIMARY KEY,
    run_id            INTEGER NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
    job_key           TEXT NOT NULL,
    name              TEXT NOT NULL,
    matrix_json       TEXT NOT NULL DEFAULT '{}',
    state             TEXT NOT NULL,
    placement         TEXT NOT NULL DEFAULT '',
    edge_id           TEXT,
    runner            TEXT NOT NULL DEFAULT '',
    exit_code         INTEGER,
    outputs_json      TEXT NOT NULL DEFAULT '{}',
    payload_json      TEXT NOT NULL DEFAULT 'null',
    continue_on_error INTEGER NOT NULL DEFAULT 0,
    log_len           INTEGER NOT NULL DEFAULT 0,
    created           INTEGER NOT NULL,
    started           INTEGER,
    finished          INTEGER
);
CREATE INDEX jobs_run ON jobs (run_id);
CREATE INDEX jobs_state ON jobs (state);
CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
PRAGMA user_version = 1;
INSERT INTO runs (id, owner, repo, private, workflow_file, workflow_name, workflow_text, number,
        event, event_json, sha, git_ref, title, actor, state, message, created, started, finished) VALUES
    (31, 'juraj', 'salmon-linux', 0, '.github/workflows/ci.yml', 'Salmon Linux', 'on: [push]', 7,
        'push', '{"ref":"refs/heads/main"}', 'c0ffee', 'refs/heads/main', 'Pack the ISO', 'juraj',
        'success', '', 4102444800, 4102444810, 4102444890);
INSERT INTO jobs (id, run_id, job_key, name, matrix_json, state, placement, runner, exit_code,
        outputs_json, payload_json, continue_on_error, log_len, created, started, finished) VALUES
    (58, 31, 'iso', 'iso (x86_64)', '{"arch":"x86_64"}', 'success', 'box', 'boxa', 0,
        '{"size":"812"}', '{"steps":[]}', 1, 640, 4102444800, 4102444810, 4102444890);
INSERT INTO settings (key, value) VALUES ('lend', 'never');
