# speedrun

A faster git replacement, written in Rust for this repository: chunked content
addressing instead of whole-file blobs, workspaces with auto-commits instead
of branches and a staging area, sync that transfers only missing chunks, and
`check` that autodetects and runs only the test suites and linters the changed
files need.

```
tools/speedrun/
  speedrun-core/   no_std (alloc) logic: objects, chunking, merge, sync
                   planning, check detection, git fast-export parser
  speedrun/        the CLI: clap commands, tracing (info), miette
                   diagnostics, filesystem store, threads, subprocesses
  speedrun-tests/  every test: tear-pbt properties over both crates
                   (see its README)
  bench-hyperfine.sh          every command against git under hyperfine,
                              warm and cold (see BENCHMARKS.md)
  bench-hyperfine-summary.py  its p25/p50/p98/p99 table
```

## How it works

Files are split into **content-defined chunks** (gear rolling hash, 1–16 KiB,
cut at the same bytes on every machine). A one-line insertion therefore
changes only the chunks near the edit — the hash resynchronises — and blobs
are just chunk lists, deduplicated across files, workspaces and clones.
Objects are BLAKE3-addressed (tag byte included in the hash), trees are nested
sorted entries, and a snapshot is a commit whose parents are the previous
snapshot of the same workspace, plus a second parent for merges.

**Workspaces** are linked worktrees over one shared object store —
`.speedrun/workspaces/<name>/` state, `.workspaces/<name>/` trees — and each
one **auto-commits**: the next speedrun command that reads the worktree
(status, snapshot, merge, sync) snapshots whatever changed since its head;
`log` and `diff` only read the history already recorded, the way `git log` and
`git show` do. There is no staging area, no branch to manage, and no watcher
daemon by default: a stat-cache makes the unchanged check a parallel `stat`
walk, and it keeps the tree it last recorded, so an unchanged worktree is
never rehashed.

**The watcher** is opt-in. `speedrun watch --background` watches the worktree
with inotify, and each command asks it over a socket which paths changed since
that command's last run, so it reads only the folders around them instead of
every file's inode; on a cold disk that is most of a command's time. Each
answer is ordered after the asking command's own writes by a cookie file: the
watcher writes it, then waits for the inotify event for it. A watcher that is
stopped, restarted, too slow, or lost events (a queue overflow) makes the next
command walk everything, as without one. `speedrun watch --stop` stops it, and
`SPEEDRUN_WATCH=off` skips it for one command.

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

**Sync** plans against the remote's reachable set: objects it already stores —
from any workspace, any earlier push — are never resent, so a small edit sends
only the changed chunks, their blob, the trees on the path and the snapshot.
Pushes must fast-forward; pulls fetch then merge.

**Git compatibility** goes through git's own fast-import/export stream format:
`import-git` turns branches into workspaces (the checked-out branch becomes
`main`), `export-git` turns workspaces back into branches, and `sync push-git`
pushes that export with git itself. The branch↔workspace mapping persists in
`.speedrun/git-map` (branch names may contain `/`; workspace names may not).
History — parents, messages, authors, times, modes — is kept; hashes change
(BLAKE3 here, SHA-1 there). Git is needed only for these commands.

## LosOS integration

speedrun is three more crates in `crates.json`, so `devenv`'s fmt/lint/test
jobs cover it like every other crate (the suite is `speedrun-tests`, which CI
runs in its tear job), and `speedrun check` inside this tree detects the
package a change belongs to and runs that package's suite in its own
directory.

On a mesh, bare speedrun remotes can be on shared storage and be named once
(`speedrun remote add meshstore /path/on/mesh-storage`, then `speedrun sync
push mesh:meshstore` from any box that mounts it). To publish where LosOS
Repos and Mesh CI can read it, `speedrun sync push-git <target>` exports and
pushes with git — a push to LosOS Repos is what triggers Mesh CI. Remote
targets may be URLs in the remotes file, e.g. `remote add lososrepos
https://<box>.local/repos/<owner>/<repo>`.

LosOS Repos keeps every repository as a speedrun store,
`<owner>/<name>.speedrun` beside `<owner>/<name>.git`, and the store is the
authoritative copy: the `.git` is served from an export of it.

- `speedrun mirror import --store S G` imports what is new in the git
  repository `G`, object by object from `git cat-file --batch`. Commits keep
  their raw git header (`Commit.git`) and annotated tags are their own object,
  so `speedrun mirror export --store S G` writes them back as one pack through
  `git index-pack` with the same SHA-1s, signatures included. Refs are under
  `refs/git/<full ref>`; `git/s2g` and `git/g2s` map ids both ways, so a pass
  that finds nothing new takes milliseconds.
- A push with git runs a `reference-transaction` hook that imports in the
  background; a push with speedrun is written to the store and is exported
  before the answer, under one lock, and a push that is not a fast-forward is
  refused.
- `speedrun serve refs|upload|receive --store S [--git-dir G]` is the server
  part of sync over HTTP, stdin to stdout, which LosOS Repos pipes at
  `/<owner>/<name>/speedrun/{refs,upload,receive}`. `speedrun clone`, `sync
  push` and `sync pull` take that address, with the token in `SPEEDRUN_TOKEN`
  or from `git credential`.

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

`refs/git` is authoritative. An import makes it match the git repository; an
export first updates it from the workspaces that a speedrun push moved, then
makes the git repository match it.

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

### Bundles

`speedrun bundle create DIR FILE` writes every file of `DIR`, ignored ones
too, into one file: the pack format above, whose first object is the
directory's tree. It names no commit and no time, so the same files give the
same bytes. `speedrun bundle extract FILE DIR` checks the hash of every
object, then writes the files into an empty `DIR` and makes no repository
there.

LosOS's offline installer medium (`nix/offline-flake.nix`) carries the
configuration this way. One file matters on a compressed stick: a store of
71,000 small objects has to be looked up file by file, and a bundle is read
from start to end.

## Artifact caching

There are three caches, all under `.speedrun/cache/` (shared by workspaces,
never snapshotted):

- **Check results.** Passing deterministic jobs (clippy, fmt, vet, ruff, mypy,
  shellcheck, nixfmt, lint/typecheck) are cached per-key in immutable files,
  keyed by a versioned structured hash of program, argv, working directory,
  tool version (`rustc -vV` for cargo), the relevant environment allowlist,
  and the blob ids of the job's full input set for that package — and verified
  against the current tree after the run, so a mid-run edit is never cached
  under a stale key. A hit replays the stored output. Test-execution results
  are deliberately **not** replayed (tests can depend on time and the
  network); their reruns are made faster instead by the Cargo target cache.
- **Cargo targets.** `cargo test`/`clippy` jobs run with a persistent
  per-package `CARGO_TARGET_DIR`, namespaced by worktree × package × mode ×
  toolchain (sharing one target dir across worktrees would leave the first
  worktree's paths in cargo's dep-info), with `sccache` as `RUSTC_WRAPPER`
  when present.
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
speedrun watch [--background|--stop]
speedrun cache key|put|get|list|stats|prune
speedrun mirror init|import|export --store <store> <git-dir>
speedrun serve refs|upload|receive --store <store> [--git-dir <git-dir>]
speedrun bundle create <dir> <file>
speedrun bundle extract <file> <dir>
```

## Benchmark

`bench-hyperfine.sh` times every command against its git counterpart
under hyperfine, warm and with the page cache dropped, and
`bench-hyperfine-summary.py` prints p25, p50, p98 and p99 of each.
A command where speedrun is slower than git at any percentile is a
bug. The latest numbers are in [BENCHMARKS.md](BENCHMARKS.md).
