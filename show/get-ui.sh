#!/usr/bin/env bash
# The web UI into a folder: built here, or taken from another job of this
# run when it does not build on this system. get-ui.sh OUT
set -uo pipefail
common="$RUNNER_TEMP/common"
rev="$(sed -n 's/.*losos-project\/common?rev=\([0-9a-f]*\).*/\1/p' Cargo.lock | head -1)"
git clone -q https://github.com/losos-project/common "$common" && git -C "$common" checkout -q "$rev"
if bash show/build-ui.sh "$common" && [ -f admin-ui/app/dist/cloud/index.html ]; then
  cp -r admin-ui/app/dist "$1"
  exit 0
fi
echo "no web UI built here, waiting for another job's"
for _ in $(seq 180); do
  for name in ui-macos ui-android; do
    gh run download "$GITHUB_RUN_ID" -R "$GITHUB_REPOSITORY" -n "$name" -D "$1" 2>/dev/null && exit 0
  done
  sleep 60
done
exit 1
