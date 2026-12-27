#!/usr/bin/env bash
# Mirrors the Flathub runtime into the LosOS Flatpak OSTree repository so a
# client can install the app without adding a Flathub remote.

set -euo pipefail

repo=${1:?usage: mirror-flatpak-runtime.sh <repo> [gpg-key-id] [gnupg-home]}
key_id=${2:-}
gpg_home=${3:-}
packaging=$(cd "$(dirname "$0")/.." && pwd)
runtime=$(cat "$packaging/flatpak/runtime-version")
remote=flathub
url=https://dl.flathub.org/repo/
ref="runtime/org.freedesktop.Platform/x86_64/$runtime"

if [ ! -d "$repo/objects" ]; then
  echo "::error::OSTree repository does not exist: $repo" >&2
  exit 1
fi
if [ -n "$key_id" ] && { [ -z "$gpg_home" ] || [ ! -d "$gpg_home" ]; }; then
  echo "::error::a GPG homedir is required to sign the mirrored runtime" >&2
  exit 1
fi

cleanup() {
  ostree remote delete --repo="$repo" --if-exists "$remote" >/dev/null 2>&1 || true
  rm -rf "$repo/refs/remotes/$remote"
}
trap cleanup EXIT

mkdir -p "$repo/refs/remotes"
ostree remote add --repo="$repo" --no-gpg-verify "$remote" "$url"
ostree pull --repo="$repo" --http-header="User-Agent=Flatpak/1.16.6" "$remote" "$ref"
commit=$(<"$repo/refs/remotes/$remote/$ref")
if [ -z "$commit" ]; then
  echo "::error::Flathub returned no commit for ${ref}" >&2
  exit 1
fi
mkdir -p "$repo/refs/heads/$(dirname "$ref")"
printf '%s\n' "$commit" > "$repo/refs/heads/$ref"
if [ -n "$key_id" ]; then
  ostree gpg-sign --repo="$repo" --gpg-homedir="$gpg_home" "$commit" "$key_id"
fi
