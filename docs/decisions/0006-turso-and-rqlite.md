# 0006 · Turso for a box's own tables, rqlite for shared ones

Status: accepted.

## Context

The services keep their tables in SQLite files, through `rusqlite` and
SQLite's C code. LosOS Login keeps its own in rqlite, and hivemind's index
is on Turso's engine already. Two engines for one job means two sets of rules
to know, and the C library is the only unsafe code most of these services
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

- An existing file is taken over in place: the format is the same.
  `Open::carry` keeps the old file as `<file>.before-turso` first and has
  the engine check the original before anything is written. A file taken
  over again, after a restore, is kept beside the first under a number.
- The engine damages a file made with `auto_vacuum` when it writes to it,
  so `losos-db` opens one for reading only. Its rows go into a new file.
- The engine has no FTS3, FTS4 or FTS5. A file with such a table cannot be
  used.
- The search in LosOS Cloud's files keeps its words in tables of its own and
  not in Turso's full-text index (its feature `fts`). That index gives
  every beginning of a word the same score, so the order of the hits means
  nothing, and it reads all of itself into memory for a search: 126 MB for
  20,000 files with 379 MB of text, where the unit may use 64 MB. The
  search ranks by BM25 as FTS5 did, and packs the words into blocks that are
  written once and merged later. One row for each word of each file is too
  slow to change: a word's rows lie together, so one file touches a page for
  each of its words, and deleting many files filled the write-ahead log.
- One process owns a file unless all of them open it with `Open::shared`.
  SQLite and Turso must not have one file open together, so a backup is
  taken with `losos-db copy` and not with `sqlite3`. SQLite would delete the
  log, with its new rows, when it closes. So `Open::shared` holds a lock
  SQLite waits for, and neither it nor `Open::carry` starts while another
  process has the file open with SQLite (`backend/db/tests/sqlite_at_work.rs`).
- A box may go back to an older version, whose SQLite writes a log of its
  own, and forward again. The engine's record of the log (`-tshm`) then
  describes the wrong one, and by it the engine drops the older version's
  rows. So the first to open a file deletes that record
  (`backend/db/tests/rollback.rs`).
- `VACUUM INTO` beside another process that writes can mix two states of the data:
  one table without a change, a later one with it. It also stops at a page
  or a table the engine cannot read. `Open::copy` reads the bytes under the
  write lock and applies the log to the copy itself, so a damaged file is
  copied as it is, and `losos-db copy` says so and ends with 3, so that a
  backup can keep its older snapshots. A 1 GB file blocks writers for under a
  second. A file its service opened without `Open::shared` is refused.
- Processes that share a file open it one at a time, under a lock on its
  folder, and the first gives a new file its first page. Without that the
  engine can report the file as damaged, or lose rows kept while two processes
  each made a first page (`backend/db/tests/crowd.rs`).
- The engine syncs a file and its log but not their folder, so a power cut
  could delete a new file with its rows. Every open that may write ends by
  syncing the folder (`backend/db/tests/names.rs`).
- Tables are opened by the account that owns them, never by root. The
  backup starts as root, so it copies through `losos-copy-db`
  (`nix/copy-db.nix`), which reads the file as its owner.
- A transaction that will write starts with `Connection::write`. One that
  reads first and writes later fails at once if another process wrote in
  between, however long the wait. `CREATE TABLE IF NOT EXISTS` is a write
  even when the table is there.
- A program opens a file it keeps for itself once: a second connection is
  refused, because closing it would drop the engine's lock. One that needs
  more connections uses `Open::shared`.
- Services keep their connections open. Many threads of two processes that
  open and close one file all the time made the engine abort in 1 of 24
  runs, with no rows lost.
- The log is only emptied by a connection that stays open. A service that
  opens one per request lets it grow, to 20 MB after 5,000 edits in a test,
  so it keeps one open or empties the log itself.
- A read-only connection makes every other connection of the same process to
  that file read-only while it is open.
- The engine is before 1.0, and sharing a file is experimental in it. Its
  version is pinned exactly, and `backend/db/tests/killed.rs` kills
  writers in the middle of their work to check that nothing kept is lost.
