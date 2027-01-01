#!/usr/bin/env bash
# Prints the commit to put a fix on. history-scrub.yml rewrites main after a
# push, so the commit a fix was written on may have left main by the time the
# fix is ready. Its rewritten copy holds the same files: that one is printed,
# or the same commit when nothing was rewritten.
#
#   main-commit.sh COMMIT BRANCH      (in a full clone)
set -euo pipefail

git fetch -q origin "$1"
git fetch -q origin "$2"
git log --format='%H %T' FETCH_HEAD |
  awk -v tree="$(git rev-parse "$1^{tree}")" '$2 == tree && !found { found = $1 } END { print found; exit !found }' || {
  echo "::error::$2 has no commit with the files of $1 any more; the next run starts again." >&2
  exit 1
}
