# 0004 · `no_std` by default

Status: accepted.

## Context

Almost every backend crate linked `std`, also the ones that only turn one value
into another: the token rules, the volume and job plans, the WebAssembly
plugins that have no operating system to call. Nothing prevented a file read or
a clock call in code that is meant to be pure, and code that LosOS
Desktop, the browser or the Solana program could share came with a
dependency on an operating system. The owner wants the backend `no_std`,
and `no_std` to be what a new crate starts as.

## Decision

A crate is `#![no_std]` and takes `alloc`. One that has to have std says so
in its `Cargo.toml`, with the reason:

```toml
[package.metadata.losos]
std = "sockets and files: it is the server"
```

A crate whose own source is `no_std` while a dependency links std names the
dependency instead: `std-dependency = "losos-plugin, whose WIT glue links std"`.
The value has to start with a dependency the crate has. A crate whose library
is `no_std` and whose program is not is split in two. Procedural macros,
build scripts, examples and tests run on a developer's machine and are left
out.

std stays in code that uses the operating system: tokio, actix, zbus, the database
engines, files, processes and sockets. lososd is such a program and cannot
be `no_std`. Its decision logic moves into a `*-core` crate next to it
(`backend/access-core`, `backend/machine-core`), and the std crate re-exports
that crate, so the callers do not change.

Rule 8 of `cargo losos-rules` checks the source and the reasons, with no
baseline. `cargo losos-rules --bare` checks the claim: it builds every
`no_std` library that names no `std-dependency` for `wasm32v1-none`, a
target that ships core and alloc and no std, so a dependency that links std
fails the build. It builds them without their default features: hivemind's
`aws` brings in aws-lc-rs, which needs std, and is on in the box's server.

## Consequences

- `serde`, `serde_json`, `anyhow` and `thiserror` are `default-features =
  false` in `[workspace.dependencies]`. A crate that needs their std part
  enables it with `features = ["std"]`.
- `HashMap` and `HashSet` are `BTreeMap` and `BTreeSet` in the `no_std`
  crates: there is no source of random keys without std. Their order is now
  the same on every run.
- `alloc`'s types are imported by name, since the prelude has none of them.
- Tests may use std, through `#[cfg(test)] extern crate std;`.
- The plugins' `.wasm` files still contain std through `losos-plugin`, which is
  in losos-project/common.
