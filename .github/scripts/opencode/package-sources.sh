#!/usr/bin/env bash
# Shows how the locked nixpkgs fetches the packages a freshness report calls
# behind, for the prompt: OpenCode sees the checkout and not nixpkgs. Reads
# the prompt so far, whose table names each attribute; prints Markdown.
#
#   package-sources.sh PROMPT_FILE
set -euo pipefail

grep -qF '| **behind** |' "$1" || exit 0

system=x86_64-linux
grep -F '| **behind** |' "$1" | sed -nE 's/^\| `[^`]+` \(`([A-Za-z0-9._-]+)`\).*/\1/p' | while read -r attribute; do
  at="$(nix eval --raw --inputs-from . "nixpkgs#legacyPackages.$system.$attribute.meta.position" 2>/dev/null)" || continue
  file="${at%:*}"
  [ -f "$file" ] || continue
  printf '\n### How nixpkgs fetches %s (%s)\n\n```nix\n' "$attribute" "${file#/nix/store/*/}"
  nix eval --json --inputs-from . "nixpkgs#legacyPackages.$system.$attribute.src.urls" 2>/dev/null | sed 's/^/# fetched from: /' || true
  printf '\n'
  grep -nE -A10 '^ *(version|src|patches|hash|sha256) *=' "$file" | head -n 70
  printf '```\n'
done
