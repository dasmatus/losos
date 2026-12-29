# Point this shell's Nix at the hosted GHCR-backed cache proxy on Render
# (render.yaml at the repo root; tools/ghcr-cache/Dockerfile). Nothing runs
# locally any more: the appliance and installer keep their own local copy
# of the same script (modules/cache.nix), and this is the developer-machine
# half. To run the proxy by hand instead, start tools/losos-ghcr-cache.py
# yourself and set LOSOS_GHCR_CACHE_URL=http://127.0.0.1:8787.
#
# Source from devenv's enterShell or `nix develop` (see flake.nix). The
# substituter URL and signing key are parsed out of flake.nix's nixConfig,
# so the two cannot silently disagree; LOSOS_GHCR_CACHE_URL overrides the
# URL. Only settings NIX_CONFIG does not already have are added, matched
# at line start with the whole name, so sourcing twice stays idempotent.
set -euo pipefail

losos_dev_cache() {
  local root subst flake_key flake_subst existing
  root="${LOSOS_ROOT:-${DEVENV_ROOT:-$(git rev-parse --show-toplevel 2>/dev/null || pwd)}}"

  # The client settings' source of truth is flake.nix's `nixConfig` (the
  # flake applies it itself for `nix develop`; devenv's own commands
  # evaluate against cachix/devenv, so this script copies the same values
  # into NIX_CONFIG here).
  flake_key=$(sed -n 's/.*extra-trusted-public-keys = "\([^"]*\)".*/\1/p' "$root/flake.nix" | head -1)
  flake_subst=$(sed -n 's/.*extra-substituters = "\([^"]*\)".*/\1/p' "$root/flake.nix" | head -1)
  subst="${LOSOS_GHCR_CACHE_URL:-$flake_subst}"
  if [ -z "$subst" ]; then
    echo "losos dev cache: flake.nix names no substituter and LOSOS_GHCR_CACHE_URL is unset; leaving NIX_CONFIG alone" >&2
    return 0
  fi
  if [ -n "$flake_subst" ] && [ "$subst" != "$flake_subst" ]; then
    echo "losos dev cache: using $subst instead of flake.nix's $flake_subst (LOSOS_GHCR_CACHE_URL)"
  fi

  existing="${NIX_CONFIG:-}"
  add() {
    if [ -z "$existing" ] || ! printf '%s' "$existing" | grep -Eq "^$1[[:space:]]*="; then
      export NIX_CONFIG="${NIX_CONFIG:+$NIX_CONFIG$'\n'}$1 = $2"
    fi
  }
  if [ -n "$flake_key" ]; then
    add extra-trusted-public-keys "$flake_key"
  else
    echo "losos dev cache: could not read the signing key from $root/flake.nix; leaving NIX_CONFIG alone" >&2
  fi
  add extra-substituters "$subst"
  add connect-timeout 5
  add always-allow-substitutes true
  echo "losos dev cache: substituting from $subst"
}

losos_dev_cache
