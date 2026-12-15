# speedrun

A faster git replacement, built from scratch in Rust for this repository:
chunked content addressing instead of monolithic blobs, workspaces with
auto-commits instead of branches and a staging area, sync that transfers
only missing chunks, and `check` that autodetects and runs only the test
suites and linters the changed files need.

```
tools/speedrun/
  speedrun-core/   no_std (alloc) logic: objects, chunking, merge, sync
                   planning, check detection, git fast-export parser
  speedrun/        the CLI: clap commands, tracing (info), miette
                   diagnostics, filesystem store, threads, subprocesses
  bench.py         median benchmark vs git (see below)
```

## How it works

Files are split into **content-defined chunks** (gear rolling hash,
1–16 KiB, awaited out at the same bytes on every machine). A one-line
insertion therefore disturbs only the chunks near the edit — the hash
resynchronises — and blobs are just chunk lists, deduplicated across
files, workspaces and clones for free. Objects are BLAKE3-addressed
(tag byte included in the hash), trees are nested sorted entries, and a
snapshot is a commit whose parents are the previous snapshot of the
same workspace, plus a second parent for merges.

**Workspaces** are linked worktrees over one shared object store —
`.speedrun/workspaces/<name>/` state, `.workspaces/<name>/` trees — and
each one **auto-commits**: the next speedrun invocation in a workspace
snapshots whatever changed since its head. There is no staging area,
no branch bookkeeping, and no watcher daemon burning cycles for the
laziness: a stat-cache makes the unchanged check a `stat` walk.

**Merges** are three-way at path, chunk and line granularity. Disjoint
edits merge by construction, identical edits merge once, and only
overlapping edits to the same chunk-and-line, delete-versus-modify and
type changes are conflicts — reported by path with both sides' work
preserved. No system can merge two different rewrites of the same line;
speedrun's claim is that everything else never becomes a conflict.
When one happens, the worktree is left as the merge result: what
merged, our side of each conflict, and `<<<<<<<` / `=======` /
`>>>>>>>` markers around the overlapping lines of each text file.
Nothing is snapshotted while a marker is left; once they are edited
away, the next command's auto-snapshot records the merge with both
parents. `speedrun merge --abort` drops it instead.

**Sync** plans against the far side's reachable set: objects it already
stores — from any workspace, any earlier push — are never resent, so a
small edit syncs as the touched chunks, their blob, the trees on the
path and the snapshot. Pushes must fast-forward; pulls fetch then merge.

**Git compatibility** goes through git's own fast-import/export stream
format: `import-git` turns branches into workspaces (the checked-out
branch becomes `main`), `export-git` turns workspaces back into
branches, and `sync push-git` pushes that export with git itself. The
branch↔workspace mapping persists in `.speedrun/git-map` (branch names
may contain `/`; workspace names may not). History — parents, messages,
authors, times, modes — survives; hashes change (BLAKE3 here, SHA-1
there). Git is needed only for these commands.

## LosOS integration

speedrun is two more crates in `crates.json`, so `devenv`'s fmt/lint/test
lanes cover it like every other crate, and `speedrun check` inside this
tree detects the package a change belongs to and runs that package's
suite in its own directory.

On a mesh, bare speedrun remotes can live on shared storage and be named
once (`speedrun remote add meshstore /path/on/mesh-storage`, then
`speedrun sync push mesh:meshstore` from any box that mounts it). To
publish where LosOS Repos and Mesh CI can see it, `speedrun sync
push-git <target>` exports and pushes with git — a push to LosOS Repos
is what triggers Mesh CI. Remote targets may be URLs in the remotes
file, e.g. `remote add lososrepos https://<box>.local/repos/<owner>/<repo>`.

LosOS Repos keeps every repository as a speedrun store,
`<owner>/<name>.speedrun` beside `<owner>/<name>.git`, and the store is
the copy that counts: the `.git` is served from an export of it.

- `speedrun mirror import --store S G` takes in what is new in the git
  repository `G`, object by object from `git cat-file --batch`. Commits keep
  their raw git header (`Commit.git`) and annotated tags are their own
  object, so `speedrun mirror export --store S G` writes them back as one
  pack through `git index-pack` with the same SHA-1s, signatures included.
  Refs live under `refs/git/<full ref>`; `git/s2g` and `git/g2s` map ids
  both ways, so a pass that finds nothing new costs milliseconds.
- A push with git runs a `reference-transaction` hook that imports in the
  background; a push with speedrun lands in the store and is exported before
  the answer, under one lock, and a push that is not a fast-forward is
  refused.
- `speedrun serve refs|upload|receive --store S [--git-dir G]` is the
  server half of sync over HTTP, stdin to stdout, which LosOS Repos pipes
  at `/<owner>/<name>/speedrun/{refs,upload,receive}`. `speedrun clone`,
  `sync push` and `sync pull` take that address, with the token in
  `SPEEDRUN_TOKEN` or from `git credential`.

### The git mirror

Inside a mirror store, beside speedrun's own `objects/`:

```text
refs/workspaces/    one workspace per git branch (HEAD's is main)
refs/git/<ref>      every git ref, full name, as a speedrun id
git-head            HEAD: "ref: refs/heads/main" or a speedrun id
git-map             branch <TAB> workspace
git/s2g/ab/cd…      speedrun id -> git SHA-1
git/g2s/ab/cd…      git SHA-1 -> speedrun id
git/lock            held while importing or exporting
```

`refs/git` is the truth. An import makes it match the git repository; an
export first folds workspaces that a speedrun push moved into it, then makes
the git repository match it.

### Sync over HTTP

```text
GET  …/speedrun/refs     "<workspace> <id>" per line
POST …/speedrun/upload   "want <id>" and "have <id>" lines in, a pack out
POST …/speedrun/receive  "update <workspace> <old|-> <new>" lines, a blank
                         line and a pack in; "ok <ws>" or "ng <ws> <reason>"
                         per update out
```

A pack is `SRP1`, then per object its 32-byte id, a big-endian u32 length
and the object's stored bytes, then 32 zero bytes. The receiver hashes every
object before keeping it. The client runs curl, so TLS, proxies and
certificates are curl's.

## Artifact caching

Caches are heavy and layered, all under `.speedrun/cache/` (shared by
workspaces, never snapshotted):

- **Check results.** Green deterministic jobs (clippy, fmt, vet, ruff,
  mypy, shellcheck, nixfmt, lint/typecheck) are cached per-key in
  immutable files, keyed by a versioned structured hash of program,
  argv, working directory, tool version (`rustc -vV` for cargo), the
  relevant environment allowlist, and the blob ids of the job's full
  input set for that package — and verified against the live tree
  after the run, so a mid-run edit is never cached under a stale key.
  A hit replays the stored output. Test-execution results are
  deliberately **not** replayed (tests can depend on time and the
  network); their reruns are made cheap instead by the layer below.
- **Cargo targets.** `cargo test`/`clippy` jobs run with a persistent
  per-package `CARGO_TARGET_DIR`, namespaced by worktree × package ×
  mode × toolchain (sharing one target dir across worktrees would
  anchor cargo's dep-info to the first worktree's paths), with
  `sccache` as `RUSTC_WRAPPER` when present.
- **Generic artifacts.** `cache put NAME --key MATERIAL PATH…` stores
  any directory as a GC-pinned tree in the chunk store, write-once per
  key; `cache get` restores it, `cache key` hashes files or stdin so a
  lockfile can be the key, `cache list/stats/prune` manage it. Prune
  drops expired check entries, cargo target dirs and artifact refs;
  `gc` additionally keeps unreachable objects younger than a day,
  since a mesh peer's ref may simply not have replicated yet.

## Checks autodetection

`speedrun check` diffs the latest snapshot against its parent (or the
whole tree with `--all`), reads manifests and scripts from the tree,
and runs — in parallel, bounded by `-j` — only what intersects:

| Changed | Runs (in the package's own directory) |
|---|---|
| `.rs` / `Cargo.toml` | `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check` (per package in a monorepo) |
| `.py` / `pyproject.toml` | `python3 -m pytest -q` if pytest config/tests exist, `ruff check <files>`, `mypy` if configured |
| JS/TS / `package.json` | the package's `test`/`lint`/`typecheck` scripts via its lockfile's manager (bun/pnpm/yarn/npm) |
| `.go` / `go.mod` | `go test ./...`, `go vet ./...` per module |
| `.nix` | `nixfmt --check <files>`; `nix flake check --no-build` only when `flake.nix` itself changed |
| `.sh` | `shellcheck <files>` |
| C/C++ / `Makefile` | `make test` when a `test` target exists |

A missing tool is a skip, reported as such, not a failure.

## Commands

```
speedrun init [PATH]          speedrun merge <workspace>|--abort
speedrun clone <SRC> [DST]    speedrun restore <snapshot-prefix>
speedrun status               speedrun sync push|pull <remote>
speedrun diff                 speedrun sync push-git <target>
speedrun snapshot             speedrun remote add|list|remove …
speedrun log [-n N]           speedrun check [--all] [--force]
speedrun workspace list|new|switch|remove
speedrun import-git <repo>    speedrun verify
speedrun export-git <target>  speedrun gc
speedrun cache key|put|get|list|stats|prune
speedrun mirror init|import|export --store <store> <git-dir>
speedrun serve refs|upload|receive --store <store> [--git-dir <git-dir>]
```

## Benchmark

`bench.py` (300 files × ~16 KiB of varied text, median over fresh
copies, release build). Both scripts take the binary as their first
argument or in `$SPEEDRUN`, else use `speedrun/target/release/speedrun`;
`BENCH_REPS` sets the rep count, and `bench-recreate.py` recreates the
repository it sits in unless `BENCH_SRC` names another:

```
git_initial_ms: 78.2 ms         sr_initial_ms: 43.4 ms
git_noop_status_ms: 4.1 ms      sr_noop_status_ms: 4.1 ms
git_edit_push_ms: 22.6 ms       sr_edit_push_ms: 11.3 ms
speedrun one-line push: 4 object(s), 20390 byte(s)
```

Percentiles from a 100-rep run of the same script (`BENCH_REPS=100`)
under machine load (load average ~13/16 cores, so absolute values are
inflated; the git/speedrun ratios are the signal):

| phase | p25 | p50 | p98 | p99 |
|---|---|---|---|---|
| git initial | 110.4 ms | 112.0 ms | 252.4 ms | 252.6 ms |
| speedrun initial | 67.4 ms | 68.8 ms | 240.2 ms | 296.8 ms |
| git no-op status | 5.1 ms | 5.5 ms | 12.9 ms | 15.9 ms |
| speedrun no-op status | 5.8 ms | 6.1 ms | 25.1 ms | 30.7 ms |
| git edit+push | 34.3 ms | 35.2 ms | 105.2 ms | 107.1 ms |
| speedrun edit+push | 15.9 ms | 16.5 ms | 50.8 ms | 57.4 ms |

Cold runs (`BENCH_REPS=25`; application caches cold — speedrun's
stat-cache deleted so every file is re-read and re-hashed, git's
index invalidated by touching every mtime; cold push = bare remote
wiped and full history re-sent):

| phase | git p50 | speedrun p50 |
|---|---|---|
| cold status | 35.0 ms | 19.4 ms |
| cold push (full history) | 337.1 ms | 25.6 ms |

Full-history recreation (`bench-recreate.py`, 13 cold reps each,
destinations wiped between reps; percentiles nearest-rank, p95/p99
are the max at this n; the run straddled a load drop, hence the
bimodal tails):

| recreation | git p25/p50/p95/p99 | speedrun p25/p50/p95/p99 |
|---|---|---|
| full (all refs) | 23.1 / 35.2 / 35.8 / 35.8 s | 102.4 / 163.5 / 181.6 / 181.6 s |
| single branch + worktree | 24.1 / 25.0 / 38.6 / 38.6 s | 73.0 / 123.3 / 131.4 / 131.4 s |

The outputs differ: git's full recreation is a bare mirror
(1.46 GB, no worktrees), speedrun's materialises all 16 branch
worktrees (13.3 GB). Single-branch sizes are comparable
(git 2.09 GB, speedrun 2.27 GB). Recreation is where git's
decades of pack machinery wins outright — speedrun's import goes
through the fast-export text stream and writes one file per chunk;
its wins are steady-state (status, check, incremental sync), not
bulk history transfer.


Honest reading: the initial snapshot is ~45% faster than
`git add`+`commit` (parallel hashing, no index lock, no delta
plumbing); a no-op `status` is at parity within noise (both ~4 ms —
process start dominates at this tree size); and the one-line edit
push is ~2x faster in wall time (kind-directed planning plus a
parallel raw copy), while git's delta-compressed pack for the edit
is under 1 KiB — still smaller than speedrun's raw chunks.
speedrun's sync win is not per-edit bytes against a delta encoder;
it is dedup (unchanged content is never resent, across files,
workspaces and clones), predictable transfer with no pack
generation, and an unchanged tree costing zero objects at all. The
second push of an unchanged snapshot is `0 object(s), 0 byte(s)` —
try it: the test suite asserts a one-line edit after a 256 KiB file
syncs in at most a dozen objects.
