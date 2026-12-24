# 0006 · Turso for a box's own tables, rqlite for shared ones

Status: accepted.

## Context

The services keep their tables in SQLite files, through `rusqlite` and
SQLite's C code. LosOS Login keeps its own in rqlite, and hivemind's index
is on Turso's engine already. Two engines for one job means two sets of
habits, and the C library is the only unsafe code most of these services
link.

## Decision

- Data that belongs to one box is a file on Turso's engine, embedded in the
  service and never Turso Cloud. Services reach it through `losos-db`
  (`backend/db`), whose calls block and are named as `rusqlite` names them.
- Data several boxes must share is in rqlite. Each application has its own
  node and password, because rqlite's permissions are not per table.
- Synapse and Stalwart keep the stores they support. Turso cannot open a
  file that holds Synapse's FTS4 tables, and Stalwart would need a fork.

## Consequences

- An existing file is taken over where it lies: the format is the same.
  `Open::carry` keeps the old file as `<file>.before-turso` first and has
  the engine check the original before anything is written. A file taken
  over again, after a restore, is kept beside the first under a number.
- The engine damages a file made with `auto_vacuum` when it writes to it,
  so `losos-db` opens one for reading only. Its rows go into a new file.
- The engine has no FTS3, FTS4 or FTS5. A file with such a table cannot be
  used, and text search needs Turso's own index (the feature `search`).
- One process owns a file unless all of them open it with `Open::shared`.
  SQLite and Turso must not have one file open together, so a backup is
  taken with `losos-db copy` and not with `sqlite3`. SQLite would delete
  the log, new rows and all, when it closes. So `Open::shared` holds a lock
  SQLite waits for, and neither it nor `Open::carry` starts while another
  process has the file open with SQLite (`backend/db/tests/sqlite_at_work.rs`).
- `VACUUM INTO` beside another process that writes can mix two moments:
  one table without a change, a later one with it. `Open::copy` reads the
  bytes under the write lock instead and runs the command on those. A 1 GB
  file holds writers up for under a second. A file its service opened
  without `Open::shared` is refused.
- Processes that share a file open it one at a time, under a lock on its
  folder, and the first gives a new file its first page. Without that the
  engine can call the file damaged, or lose rows kept while two processes
  each made a first page (`backend/db/tests/crowd.rs`).
- Tables are opened by the account that owns them, never by root. The
  backup starts as root, so it copies through `losos-copy-db`
  (`nix/copy-db.nix`), which reads the file as its owner.
- A transaction that will write starts with `Connection::write`. One that reads first and writes later
  fails at once if another process wrote in between, however long the wait.
- The engine is before 1.0, and sharing a file is experimental in it. Its
  version is pinned exactly, and `backend/db/tests/killed.rs` kills
  writers in the middle of their work to check that nothing kept is lost.
