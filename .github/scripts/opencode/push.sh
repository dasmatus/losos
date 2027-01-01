#!/usr/bin/env bash
# Puts OpenCode's change on a branch: applies fix.patch to the clean checkout
# in the current directory, holds it to patch-guard.ts again, commits and
# pushes. Runs in the job that has the push token, and runs nothing the
# change contains: hooks are off and only the bot's own scripts are used.
#
#   TOKEN=… push.sh RESULT_DIRECTORY BRANCH SUBJECT
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
if [ -z "${TOKEN:-}" ]; then
  echo "::error::LOCKFILE_UPDATE_TOKEN is not set; nothing pushed."
  exit 1
fi
git apply --index --binary "$1/fix.patch"
# From outside the checkout: Bun reads a bunfig.toml where it is started, and
# one there could name code to load.
(change="$PWD" && cd "$here" && env -u TOKEN bun patch-guard.ts "$change")
git -c core.hooksPath=/dev/null \
  -c user.name="github-actions[bot]" \
  -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
  commit -q -m "$3"
auth="$(printf 'x-access-token:%s' "$TOKEN" | base64 -w0)"
# A plain push: if the branch moved meanwhile it fails, and the next run
# starts again from the new tip.
git -c core.hooksPath=/dev/null -c http.https://github.com/.extraheader="AUTHORIZATION: basic ${auth}" \
  push origin "HEAD:refs/heads/$2"
