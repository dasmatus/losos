#!/usr/bin/env bash
# The web UI from this checkout, without Nix: build-ui.sh COMMON-CHECKOUT
set -euxo pipefail
LOSOS_COMMON="$(cd "$1" && pwd)"
command -v cygpath >/dev/null && LOSOS_COMMON="$(cygpath -m "$LOSOS_COMMON")"
export LOSOS_COMMON
rustup target add wasm32-unknown-unknown
want="$(grep -A1 'name = "wasm-bindgen"' Cargo.lock | sed -n 's/version = "\(.*\)"/\1/p')"
command -v wasm-bindgen || cargo install --locked "wasm-bindgen-cli@$want"
cd admin-ui/app
bun install --frozen-lockfile
for crate in core rules mdx sheets; do bun scripts/lab-core.ts "$crate"; done
bun build.ts
