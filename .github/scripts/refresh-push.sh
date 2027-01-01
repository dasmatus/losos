#!/usr/bin/env bash
# Puts a checked lockfile refresh on the newest main and pushes it
# (.github/workflows/lockfile-updates.yml). $1 is the bundle with its commits.
# DUE=true leaves out `[skip ci]`, for a commit the week's release is made from.
set -euo pipefail

# Read whole before it runs: the rebase below changes the files in this tree.
main() {
  [ -n "${LOCKFILE_UPDATE_TOKEN:-}" ] || fail "LOCKFILE_UPDATE_TOKEN is required to push to main"
  git config user.name "github-actions[bot]"
  git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
  git fetch "$1" HEAD:refs/heads/refresh

  # Held to main's own copy of the rules, before the refresh is checked out:
  # the job that made it has run code out of new libraries and from a model.
  base="$(git merge-base origin/main refresh)"
  touched="$(git diff --name-only "$base" refresh -- .github nix/hooks)"
  [ -z "$touched" ] || fail "the refresh changes $touched"
  bun .github/scripts/refresh-fix.ts "$base" refresh

  # main moved while the hooks ran. A lock file that changed there too is a
  # conflict: it stops here, and the next day starts afresh.
  git checkout --quiet refresh
  git rebase origin/main
  if [ "$DUE" != true ]; then
    git commit --amend --allow-empty --quiet \
      --message "$(git log -1 --format=%B)" --message "[skip ci]"
  fi

  auth="$(printf 'x-access-token:%s' "$LOCKFILE_UPDATE_TOKEN" | base64 -w0)"
  git -c http.https://github.com/.extraheader="AUTHORIZATION: basic ${auth}" \
    push origin refresh:main
}

fail() {
  echo "::error::$1; nothing pushed."
  exit 1
}

main "$@"
exit
