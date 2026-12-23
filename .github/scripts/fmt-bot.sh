#!/usr/bin/env bash
# After `cargo fmt --all` in CI: commit the result.
#
# On the default branch, open or update a pull request. The ruleset on
# `main` refuses a bot push (required `result` check and CodeQL).
# On any other branch, push the commit back onto that branch, as before.
#
# Env: DEFAULT_BRANCH, GITHUB_REF_NAME, GH_TOKEN, GH_REPO, HAS_PUSH_TOKEN,
#      WORKFLOW_TOKEN (the workflow's own token, for a refused PAT).
set -euo pipefail

BOT_BRANCH=bot/cargo-fmt

# Clear the extraheader actions/checkout persisted, then set one. Sending
# both makes GitHub answer 400 "Duplicate header" (see sync-version.ts).
push_with_token() {
  local token="$1"
  shift
  local auth
  auth="$(printf 'x-access-token:%s' "$token" | base64 -w0)"
  git -c http.https://github.com/.extraheader= \
      -c http.https://github.com/.extraheader="AUTHORIZATION: basic ${auth}" \
      push "$@"
}

push_back() {
  local current="$1"
  git commit -am "style: cargo fmt [skip ci]"
  git pull --rebase origin "$current"
  if ! push_with_token "$GH_TOKEN" origin "HEAD:$current"; then
    [ "${HAS_PUSH_TOKEN:-}" = true ] && [ -n "${WORKFLOW_TOKEN:-}" ] || return 1
    echo "::warning::LOCKFILE_UPDATE_TOKEN was refused; pushing with the workflow token"
    git push origin "HEAD:$current"
  fi
}

upsert_pr() {
  local default_branch="$1"
  local personal="$2"
  local body url
  body="$(mktemp)"
  cat >"$body" <<EOF
Mechanical \`cargo fmt\` from the CI fmt-bot. \`$default_branch\` refuses a
direct bot push (required checks and CodeQL), so this is a pull request.

## Screenshots

No visible change. Formatting only.

## Tested

The pull request's own CI run.
EOF
  url="$(
    gh pr list --repo "$GH_REPO" --base "$default_branch" --state open \
      --json url,headRefName,isCrossRepository \
      --jq ".[] | select(.headRefName == \"$BOT_BRANCH\" and (.isCrossRepository | not)) | .url" \
      | head -n1
  )"
  if [ -n "$url" ]; then
    gh pr edit "$url" --repo "$GH_REPO" \
      --title "style: cargo fmt" --body-file "$body"
    echo "refreshed $url"
  else
    url="$(
      gh pr create --repo "$GH_REPO" --base "$default_branch" --head "$BOT_BRANCH" \
        --title "style: cargo fmt" --body-file "$body"
    )"
    echo "opened $url"
  fi
  if [ "$personal" != true ]; then
    gh workflow run ci.yml --repo "$GH_REPO" --ref "$BOT_BRANCH" || true
  fi
  gh pr merge --repo "$GH_REPO" --auto --squash "$url" || \
    echo "auto-merge not armed"
}

open_or_update_pr() {
  local default_branch="$1"
  local personal="${HAS_PUSH_TOKEN:-}"
  git checkout -B "$BOT_BRANCH"
  git commit -am "style: cargo fmt"
  if ! push_with_token "$GH_TOKEN" --force origin "HEAD:refs/heads/$BOT_BRANCH"; then
    [ "$personal" = true ] && [ -n "${WORKFLOW_TOKEN:-}" ] || return 1
    echo "::warning::LOCKFILE_UPDATE_TOKEN was refused; pushing with the workflow token"
    git push --force origin "HEAD:refs/heads/$BOT_BRANCH"
    export GH_TOKEN="$WORKFLOW_TOKEN"
    personal=false
  fi
  upsert_pr "$default_branch" "$personal"
}

if git diff --quiet; then
  echo "already formatted; nothing to do"
  exit 0
fi

echo "rustfmt changed:"
git --no-pager diff --stat

git config user.name  "losos-fmt-bot"
git config user.email "losos-fmt-bot@users.noreply.github.com"

default_branch="${DEFAULT_BRANCH:?}"
current="${GITHUB_REF_NAME:?}"
: "${GH_TOKEN:?}"
: "${GH_REPO:?}"

if [ "$current" = "$default_branch" ]; then
  open_or_update_pr "$default_branch"
else
  push_back "$current"
fi
