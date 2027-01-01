#!/usr/bin/env bash
# Runs fix.sh as an account of its own on the runner. The checks run code a
# model wrote, and these jobs run on the default branch: whoever reaches the
# runner's own account there can write the build cache main reads. The guest
# has no sudo and sees neither that account's files nor its processes' memory.
# It gets a clone of its own, and what it leaves is read back with its rights.
#
#   REPO=owner/name guest.sh COMMIT PROMPT_FILE OUT_DIRECTORY
#
# MODEL and TARGET are handed on to fix.sh. OUT_DIRECTORY also gets `base`,
# the commit the change is written on.
set -euo pipefail

commit="$1"
prompt="$2"
out="$3"
guest=opencode
home="/home/$guest"
tools=/opt/losos-opencode
[[ "$commit" =~ ^[0-9a-f]{40}$ ]]

sudo useradd --create-home --shell /bin/bash "$guest"
# This checkout's scripts, owned by root, so that the guest can only read them.
sudo mkdir -p "$tools"
git -C "$(dirname "$0")/../../.." archive --format=tar HEAD .github nix | sudo tar -x -C "$tools"
sudo install -Dm755 "$(command -v bun)" "$tools/bin/bun"
sudo install -m644 "$prompt" "$tools/prompt.md"

# A clean environment: nothing of the runner's, its tokens least of all.
as_guest() {
  sudo -H -u "$guest" env -i -C "$home" HOME="$home" USER="$guest" LANG=C.UTF-8 \
    PATH="$tools/bin:/nix/var/nix/profiles/default/bin:$(dirname "$(command -v opencode)"):/usr/local/bin:/usr/bin:/bin" \
    REPO="$REPO" COMMIT="$commit" MODEL="${MODEL:-}" TARGET="${TARGET:-}" TOOLS="$tools" "$@"
}

as_guest bash -euo pipefail -c '
  git clone -q "https://github.com/$REPO" work
  cd work
  # By its id: history-scrub.yml may have rewritten the branch it was on.
  git fetch -q origin "$COMMIT"
  git checkout -q --detach "$COMMIT"
  bash "$TOOLS/.github/scripts/opencode/fix.sh" "$TOOLS/prompt.md" "$HOME/result"
'
sudo pkill -KILL -u "$guest" || true

mkdir -p "$out"
for name in outcome fix.patch answer.md built model; do
  if as_guest test -f "$home/result/$name"; then as_guest cat "$home/result/$name" >"$out/$name"; fi
done
echo "$commit" >"$out/base"
