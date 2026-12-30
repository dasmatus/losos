#!/usr/bin/env bash
# Gets the CI image of losos-project/common ready for a LosOS job: the cache,
# the build sandbox, and the few tools the steps call by name. Called by
# action.yml; the job must run the image with `options: --privileged`.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# The runner mounts HOME from the host, owned by its own user. Nix and git
# distrust a home that is not theirs. XDG_CACHE_HOME must follow HOME, or the
# compiler caches would not be where actions/cache looks (~/.cache).
chown "$(id -u):$(id -g)" "$HOME"
echo "XDG_CACHE_HOME=$HOME/.cache" >> "$GITHUB_ENV"

# The image turns the sandbox off, for hosts that cannot give it namespaces.
# What these jobs build is signed and served to boxes, so it is built in the
# sandbox or not at all: `sandbox-fallback` would drop it without a word.
{
  echo
  cat "$here/nix.conf"
  echo "sandbox = true"
  echo "sandbox-fallback = false"
  echo "filter-syscalls = true"
} >> /etc/nix/nix.conf
if [ -n "${GITHUB_ACCESS_TOKEN:-}" ]; then
  echo "access-tokens = github.com=$GITHUB_ACCESS_TOKEN" >> /etc/nix/nix.conf
fi

# Docker leaves IPv6 off in a container, on loopback too. Tests bind ::1.
ipv6=/proc/sys/net/ipv6/conf/lo/disable_ipv6
if [ -e "$ipv6" ]; then echo 0 > "$ipv6"; fi

# What the steps call and a bare runner has. From the image's own nixpkgs, so
# nothing is evaluated twice. `glibc.bin` is ldd, `unzip` is for setup-bun.
tools=(gh glibc.bin jq openssl python3 unzip)
nix build --no-link --print-out-paths "${tools[@]/#/nixpkgs#}" |
  sed 's|$|/bin|' >> "$GITHUB_PATH"
