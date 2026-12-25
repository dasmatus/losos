# speedrun design notes

The long reasons behind choices that the code's short doc comments only name.

## Store and snapshots

- Files are split into content-defined chunks (a gear rolling hash), and each
  chunk is addressed by its BLAKE3 hash. A blob lists chunks, a tree holds
  sorted entries, and a snapshot is a commit over a tree whose parent is the
  previous snapshot of the same workspace (two parents for a merge).
- `speedrun-core` has no std, no filesystem and no processes. The CLI does all
  input and output: disk, threads and subprocesses. That keeps the merge and
  sync rules testable against an in-memory store.
- Snapshots are lazy. No daemon watches the tree by default; the next command
  in a workspace snapshots what changed since its head. The stat cache turns
  that into a walk of `stat` calls rather than a re-read of every file.
- The watcher (`speedrun watch`) is opt-in because a cold walk spends most of
  its time on disk reads: reading every inode was about 40 of the 45 ms of a
  cold no-op status on two CPUs, and no code change removes those reads. With
  it, a command rereads only the folders around the changed paths. Its token is
  written after the stat cache, so a crash between the two only makes the next
  command reread more. When the answer may be incomplete (another epoch, lost
  events, no answer within two seconds), the command does a full walk.
- The stat cache is binary because parsing a text line per file took a third
  of a no-op `status` on a tree of a few thousand files.
- The store keeps a present-set per process. It reads one of the 256 fanout
  folders only when an id in it is first asked about, because listing a store
  of 143,000 objects took longer than git took for a whole commit. The set is
  trusted only while the process runs. If another process deletes objects in
  the meantime, a miss just rewrites identical bytes. Reads never use the set.

## Sync

- Sync plans against the set of objects the remote can reach, not against file
  names. Nothing the remote already holds, from any workspace or any earlier
  push, is sent again.
- When the remote's head is an ancestor along single-parent snapshots, the plan
  is made from tree diffs, with no scan of the remote and no walk of the whole
  history. A full plan used to make a one-line push of a large tree slower than
  git.
- Walks push each child with the kind its parent implies. Chunk leaves are then
  checked without being opened. Reading and dropping every chunk had made a
  push of 47,000 objects about ten times slower to plan.

## Merge

- An edit conflicts only when both sides changed the same content in
  incompatible ways. A blob that both sides edited merges by chunk first, so
  disjoint chunk edits never conflict, and then by line.
- A conflicted text file is left in the worktree with `<<<<<<<`, `=======` and
  `>>>>>>>` blocks, one per run of lines that both sides touched.

## Git compatibility

- speedrun's store is not git's (BLAKE3 ids and chunked blobs, where git has
  SHA-1 and packs). Import and export go through git's own fast-export and
  fast-import streams instead of reimplementing pack delta chains. History is
  kept; hashes may change.
- A git branch becomes a workspace. The current workspace becomes the branch
  git had checked out, so an import followed by an export ends on the same
  branch. The map is kept in `.speedrun/git-map` because branch names may
  contain `/` and workspace names may not.
- Import streams fast-export through a channel of 8 items. Buffering the whole
  stream had peaked at 4.2 GiB of memory.

## Checks and caches

- `check` keys each result on the program, its arguments, its folder, the
  tool's `--version` and the blob ids of every file the job reads. A rerun on
  unchanged inputs replays the stored output.
- Cargo jobs get a lasting `CARGO_TARGET_DIR` per package, and `sccache` as
  `RUSTC_WRAPPER` when it is installed.
- After a run, each input's blob is checked again, so a result is never stored
  under a key that stopped matching the tree during the run.
- The artifact cache stores any folder as a tree under a caller's key. Equal
  content is deduplicated by chunk at no extra cost.

## Safety and size

- Every crate forbids `unsafe`. `InlineVec` therefore needs `Copy + Default`
  elements, because safe Rust cannot return a slice over empty slots.
