# Start the GHCR-backed Nix cache proxy for local `nix build` / `devenv shell`.
# CI does the same in .github/actions/setup-nix; this is the dev-machine half.
#
# Source from devenv's enterShell or `nix develop` (see flake.nix). Idempotent:
# a cache already listening on the port is left alone.
set -euo pipefail

losos_dev_cache() {
  local root port cache_dir script
  root="${LOSOS_ROOT:-${DEVENV_ROOT:-$(git rev-parse --show-toplevel 2>/dev/null || pwd)}}"
  port="${LOSOS_GHCR_CACHE_PORT:-8787}"
  cache_dir="${LOSOS_GHCR_CACHE_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/losos-ghcr-cache}"
  script="$root/tools/losos-ghcr-cache.py"

  export LOSOS_GHCR_CACHE_DIR="$cache_dir"
  mkdir -p "$cache_dir"

  if curl -fsS "http://127.0.0.1:${port}/nix-cache-info" >/dev/null 2>&1; then
    :
  elif [ ! -f "$script" ]; then
    echo "losos dev cache: $script missing, skipping" >&2
    return 0
  elif ! command -v aria2c >/dev/null 2>&1; then
    echo "losos dev cache: aria2c not on PATH, skipping local GHCR proxy" >&2
    return 0
  else
    nohup env LOSOS_GHCR_CACHE_PORT="$port" \
      "${PYTHON:-python3}" "$script" \
      >"$cache_dir/server.log" 2>&1 &
    echo "$!" >"$cache_dir/server.pid"
    local i
    for i in $(seq 1 20); do
      if curl -fsS "http://127.0.0.1:${port}/nix-cache-info" >/dev/null 2>&1; then
        echo "losos dev cache: http://127.0.0.1:${port}/ ready"
        break
      fi
      sleep 1
    done
    if ! curl -fsS "http://127.0.0.1:${port}/nix-cache-info" >/dev/null 2>&1; then
      echo "losos dev cache: proxy did not start; see $cache_dir/server.log" >&2
      tail -n 20 "$cache_dir/server.log" >&2 || true
    fi
  fi

  local subst flake_subst flake_key existing
  subst="http://127.0.0.1:${port}"

  # The client settings' source of truth is flake.nix's `nixConfig` (the
  # flake applies it itself for `nix develop`; devenv's own commands
  # evaluate against cachix/devenv, so this script copies the same values
  # into NIX_CONFIG here). The key is parsed out of that block, so the two
  # cannot silently disagree when the key or the port changes; the
  # substituter is the proxy this script just launched.
  flake_key=$(sed -n 's/.*extra-trusted-public-keys = "\([^"]*\)".*/\1/p' "$root/flake.nix" | head -1)
  flake_subst=$(sed -n 's/.*extra-substituters = "\([^"]*\)".*/\1/p' "$root/flake.nix" | head -1)
  if [ -n "$flake_subst" ] && [ "$flake_subst" != "$subst" ]; then
    echo "losos dev cache: flake.nix nixConfig names $flake_subst, this proxy is $subst" >&2
  fi

  # Add only the settings NIX_CONFIG does not already have, matched at
  # line start with the whole name: a mere mention of a setting's name
  # somewhere else (a comment, another cache's URL) must not suppress
  # the LosOS value.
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
}

losos_dev_cache
