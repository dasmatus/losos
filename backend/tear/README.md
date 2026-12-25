# losos-tear-suites

Property-based test suites for `losos-edge-path` and `losos-sheets-core`, built on [`tear-pbt`](https://github.com/anomalyco/tear). The pinned `tear-pbt` revision is in `Cargo.toml`. Failed cases are replayed from, and saved under, `.tear-failures/`.

## Run

```sh
cargo test --manifest-path backend/tear/Cargo.toml
```

## Replay

```sh
PBT_REPLAY=<tpbt1_ token> cargo test --manifest-path backend/tear/Cargo.toml --test <file> <property>
```

`<file>` is `edge_path`, `edge_path_order`, `edge_path_endpoint`, `sheets_core` or `sheets_core_known_bugs`; `<property>` is the test name. Replay runs the saved minimal case once, without shrinking.

## Bump the pinned rev

1. Pick the new `rev` (a full commit SHA on `https://github.com/anomalyco/tear`).
2. Edit `tear-pbt` in `backend/tear/Cargo.toml`, replacing `rev = "…"`.
3. Run `cargo test --manifest-path backend/tear/Cargo.toml`; it refreshes the workspace's `Cargo.lock`.
4. Commit `Cargo.toml` and `Cargo.lock`, then run `.github/scripts/fix-hashes.py`: it writes the new commit's hash for Nix.

## Known failures

Properties for known bugs are `#[ignore]`d. Run one with `-- --ignored <property>`. See the `known bug:` note on the attribute.
