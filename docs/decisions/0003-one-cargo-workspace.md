# 0003 · One Cargo workspace

Status: accepted. Supersedes [0001](0001-not-a-cargo-workspace.md).

## Context

Every Rust crate kept its own `Cargo.lock` and Nix pinned one vendor hash
per lock, so the same dependency could have several versions across the
tree, every command carried `--manifest-path`, and lints, profiles and
shared dependencies were written once per crate. The owner wants one place
to manage all of it and the same clean-code lints applied to every crate.

## Decision

The root `Cargo.toml` is a workspace with every crate as a member and one
`Cargo.lock`. It defines the profiles (with per-package overrides for the
size-optimised wasm crates), the shared `[workspace.package]` and
`[workspace.dependencies]`, and `[workspace.lints]`: `unsafe_code`
forbidden, and `clippy::all`, `clippy::pedantic`, `clippy::perf` and
`too_many_lines` denied. A crate takes those lints with
`[lints] workspace = true` once its code passes them; until then it forbids
`unsafe_code` under its own `[lints.rust]`. `nix/check-crates.ts` refuses a
member that does neither, so no crate may write `unsafe`.

Nix builds every Rust package from one source and one vendored copy of the
lock (`nix/rust-workspace.nix`). Each crate is fetched by its checksum in the
lock (`nix/cargo-vendor.nix`), so a lock change changes no hash in Nix.
`crates.json` stays the list of which gates cover which crate, and
`nix/check-crates.ts` checks it against the workspace's members.

## Consequences

- One dependency bump is one lock change, and every Rust
  package rebuilds with it.
- The vendored crates are the whole workspace's, Solana, Turso and Tauri
  included, whichever package is built.
- Profiles that cannot vary per package (`lto`, `panic`) are the
  workspace's. The builds that need another one set it where they run:
  speedrun's Nix package (fat LTO, abort) and the desktop app's workflows
  (full LTO, abort), through `CARGO_PROFILE_RELEASE_*`. lososd's plugins
  get their opt-level `s` the same way. wasm32-unknown-unknown aborts on
  panic regardless.
- `cargo test --workspace` unifies features across every crate, so a crate
  whose output depends on one (`losos-mdx` and serde_json's `preserve_order`)
  must not assume that it is off.
- Outside consumers that read `backend/access` or `backend/edge-path` by
  git still can: cargo finds a package inside a workspace by name.
