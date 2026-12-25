#!/usr/bin/env bash
# The web UI from this checkout, without Nix: build-ui.sh COMMON-CHECKOUT
set -euxo pipefail
export LOSOS_COMMON="$(cd "$1" && pwd)"
rustup target add wasm32-unknown-unknown
want="$(grep -A1 'name = "wasm-bindgen"' Cargo.lock | sed -n 's/version = "\(.*\)"/\1/p')"
command -v wasm-bindgen || cargo install --locked "wasm-bindgen-cli@$want"
cd admin-ui/app
bun install --frozen-lockfile
for crate in core mdx sheets; do CARGO_TARGET_DIR="$LOSOS_COMMON/../ui-target" bun scripts/lab-core.ts "$crate"; done
bun build.ts
