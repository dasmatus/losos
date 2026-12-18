#!/usr/bin/env bash
# Step one of the merge conflict bot (.github/workflows/merge-conflicts.yml),
# run inside the pull request's checkout: merge origin/$BASE in and sort the
# conflicted paths. Lock files are settled here, by taking the base's copy
# and regenerating it from the merged manifests later; the rest are left
# for OpenCode. Writes to $GITHUB_OUTPUT:
#   conflicted  every conflicted path, space separated (empty: nothing to do)
#   files       the ones OpenCode must resolve
#   locks       the lock files taken from the base
set -euo pipefail

git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git fetch -q origin "$BASE"

if git merge --no-edit --no-ff -m "Merge branch '$BASE'" "origin/$BASE"; then
  echo "Merged cleanly; branch-update.yml takes branches like this one."
  echo "conflicted=" >>"$GITHUB_OUTPUT"
  exit 0
fi

conflicted="$(git diff --name-only --diff-filter=U | tr '\n' ' ')"
files=""
locks=""
# shellcheck disable=SC2086 # paths hold no spaces; ci-changes.ts relies on the same
for path in $conflicted; do
  case "$path" in
    */bun.lock | bun.lock | */Cargo.lock | Cargo.lock)
      git checkout --theirs -- "$path"
      locks="$locks $path"
      ;;
    *) files="$files $path" ;;
  esac
done

# A tree that brings its own OpenCode config or plugins could widen what
# the model may do; refuse it rather than run beside it.
for own in opencode.json opencode.jsonc .opencode; do
  if [ -e "$own" ]; then
    echo "::warning::the merged tree carries $own; not running OpenCode on it."
    git merge --abort
    echo "conflicted=" >>"$GITHUB_OUTPUT"
    exit 0
  fi
done

{
  echo "conflicted=${conflicted% }"
  echo "files=${files# }"
  echo "locks=${locks# }"
} >>"$GITHUB_OUTPUT"
echo "Conflicted: $conflicted"
