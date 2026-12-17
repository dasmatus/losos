#!/usr/bin/env bash
# Step two of the merge conflict bot (.github/workflows/merge-conflicts.yml):
# regenerate the lock files taken from the base, check what OpenCode left
# and commit the merge. Pushes nothing; sets `ok=true` in $GITHUB_OUTPUT
# only when every check holds:
#   - no conflict marker in any conflicted file;
#   - nothing either side added is lost (merge-conflicts-keep.ts);
#   - nothing changed outside the conflicted files, nothing new;
#   - the lock files regenerate from the merged manifests.
set -euo pipefail

fail() {
  echo "::warning::$1; nothing pushed."
  git merge --abort 2>/dev/null || true
  exit 0
}

# shellcheck disable=SC2086 # space-separated path lists, no spaces in paths
for path in $CONFLICTED; do
  if [ -f "$path" ] && grep -nE '^(<<<<<<<|=======|>>>>>>>)( |$)' "$path"; then
    fail "$path still has conflict markers"
  fi
done

# Nothing either side added may be lost; the index still holds both sides.
# shellcheck disable=SC2086
bun "$(dirname "$0")/merge-conflicts-keep.ts" $FILES || fail "the resolution dropped something one side added"

# Paths changed since the merge started, staged or not, plus new files.
touched="$(git diff --name-only HEAD | sort -u)"
untracked="$(git ls-files --others --exclude-standard)"
[ -z "$untracked" ] || fail "new files appeared: $untracked"
merged="$(git diff --name-only "HEAD...MERGE_HEAD" | sort -u)"
for path in $touched; do
  case " $CONFLICTED " in *" $path "*) continue ;; esac
  # A path the merge itself brought in from the base is fine.
  grep -qxF "$path" <<<"$merged" || fail "$path changed outside the conflicts"
done

for lock in $LOCKS; do
  dir="$(dirname "$lock")"
  case "$lock" in
    *bun.lock) (cd "$dir" && bun install --lockfile-only --ignore-scripts) || fail "bun could not regenerate $lock" ;;
    *Cargo.lock) (cd "$dir" && cargo metadata --format-version 1 >/dev/null) || fail "cargo could not regenerate $lock" ;;
  esac
done

# shellcheck disable=SC2086
git add -- $CONFLICTED
[ -z "$(git diff --name-only --diff-filter=U)" ] || fail "unmerged paths remain"
git commit -q --no-edit
echo "ok=true" >>"$GITHUB_OUTPUT"
