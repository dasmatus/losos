# speedrun-tests

speedrun's tests, apart from the two crates they test. Every test is a
property on [`tear-pbt`](https://github.com/anomalyco/tear): it states
a rule for every generated input, shrinks a failure to a minimal case
and prints a token that replays it. The pinned `tear-pbt` revision is
in `Cargo.toml`.

- `tests/core.rs` drives `speedrun-core`'s API: chunking, objects,
  trees, merge and conflict markers, sync planning, check detection,
  globs, the git fast-export parser and `InlineVec`.
- `tests/cli.rs` drives the `speedrun` binary in throwaway directories:
  workspaces and merges, sync, conflicts, checks, the artifact cache and
  git import and export. It builds `../speedrun` once, or runs the
  binary `SPEEDRUN_BIN` names, so the same properties can be pointed at
  an older build to show what changed. These need `git` on `PATH`.

## Run

```sh
cargo test --manifest-path tools/speedrun/speedrun-tests/Cargo.toml
```

`PBT_PROFILE=nightly` runs more cases where a property does not set its
own count.

## Replay

A failure is saved under `.tear-failures/` (ignored by git) and runs
first next time. To run only it:

```sh
PBT_REPLAY=<token> cargo test --manifest-path tools/speedrun/speedrun-tests/Cargo.toml --test <core|cli> <property>
```

## Bump the pinned rev

Change `rev` for `tear-pbt` in `Cargo.toml` to a full commit SHA of
`https://github.com/anomalyco/tear`, run the suite (it refreshes
`Cargo.lock`), and commit both. Nothing is vendored by Nix, so no hash
changes.
