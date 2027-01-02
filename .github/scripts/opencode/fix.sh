#!/usr/bin/env bash
# Has OpenCode change the checkout in the current directory until the checks
# pass, three tries at most. Run by opencode-issues.yml and
# opencode-babysit.yml, in a job that holds no secret: the checks run code a
# model wrote. Another job, which runs none of it, pushes the result.
#
#   fix.sh PROMPT_FILE OUT_DIRECTORY      TARGET=.#output that failed, or empty
#
# OUT_DIRECTORY gets `outcome`, and for a fix also fix.patch, answer.md and
# built (the flake outputs that were built); `model` names who answered.
# Outcomes:
#   fixed    the checks pass with the change
#   fine     TARGET builds as it is, so there is nothing to fix
#   none     OpenCode changed nothing
#   failed   the checks still fail after the last try
#   silent   no free model answered; try again later
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
prompt="$1"
out="$2"
mkdir -p "$out"
log="$(mktemp)"
base="$(git rev-parse HEAD)"

finish() {
  echo "$1" >"$out/outcome"
  echo "Outcome: $1"
  exit 0
}

# The hashes Nix found wrong in $log, as `specified got` pairs, for the
# placeholders alone: a hash that is really wrong is a failure.
placeholders() {
  grep -oE '(specified|got): +sha256-[A-Za-z0-9+/]{43}=' "$log" |
    awk '$1 == "specified:" { want = $2 } $1 == "got:" && want != "" { print want, $2; want = "" }' |
    grep -E '^sha256-[1-9]A{42}= ' | sort -u
}

# Build flake outputs. A hash OpenCode could not know is a placeholder that
# Nix names in its error beside the real one; put those in and build again.
# All of one round go in together: every round downloads the sources anew,
# and servers limit that. Only files of the change are touched: the
# placeholders also stand in the prompts beside this script.
build() {
  local wanted got found
  for _ in 1 2 3 4; do
    timeout 150m nix build --no-link --print-build-logs --keep-going "$@" >"$log" 2>&1 && return 0
    found="$(placeholders)"
    [ -n "$found" ] || return 1
    while read -r wanted got; do
      git diff --cached --name-only --diff-filter=d -z | xargs -0r sed -i "s|$wanted|$got|g" --
    done <<<"$found"
    git add -A
  done
  return 1
}

# What to show of $log: the lines that name a failure, which builds running
# side by side push far up, each with the patch it belongs to; then the end.
failure() {
  printf 'Lines that name a failure:\n%s\n\nThe end of the output:\n' "$(awk '
    / applying patch / { patch[$1] = $0 }
    /previously applied|FAILED|saving rejects/ { if (patch[$1]) print patch[$1]; delete patch[$1]; print }
    /[Ee]rror:|hash mismatch/' "$log" | tail -c 5000)"
  tail -c 12000 "$log"
}

# Every check, cheapest first; what failed is left in $log.
checks() {
  local targets
  bun "$here/patch-guard.ts" . >"$log" 2>&1 || return 1
  bun nix/check-code.ts "$base" >"$log" 2>&1 || return 1
  CHECK_FLAKE_JOBS=2 bun nix/check-flake.ts >"$log" 2>&1 || return 1
  mapfile -t targets < <(bun "$here/answer.ts" "$out/answer.md"; [ -z "${TARGET:-}" ] || echo "$TARGET")
  [ "${#targets[@]}" -eq 0 ] || build "${targets[@]}" || return 1
  printf '%s\n' "${targets[@]}" | sort -u >"$out/built"
}

# After a second try the answer tells of that try alone. Ask once more with the
# whole change; only the answer file is taken from what that run leaves.
describe() {
  printf '%s\n\n%s\n\nEarlier notes:\n%s\n' "$(cat "$here/describe.md")" \
    "$(head -c 60000 "$out/fix.patch")" "$(cat "$out/answer.md")" >"$log"
  MINUTES=10 losos-opencode "$(cat "$log")"
  if [ -f opencode-answer.md ]; then mv opencode-answer.md "$out/answer.md"; fi
  git checkout-index --all --force
  git clean -fdq
}

if [ -n "${TARGET:-}" ] && build "$TARGET"; then finish fine; fi
problem=""
[ -z "${TARGET:-}" ] || problem="$(printf 'Building it again fails with:\n%s' "$(failure)")"

for try in 1 2 3; do
  echo "::group::Try $try"
  ANSWERED="$out/model" losos-opencode "$(cat "$prompt")"$'\n\n'"$problem"
  asked=$?
  echo "::endgroup::"
  [ "$asked" -eq 0 ] || finish silent
  if [ -f opencode-answer.md ]; then mv opencode-answer.md "$out/answer.md"; fi
  git add -A
  git diff --cached --quiet && finish none
  if checks; then
    git diff --cached --binary --no-renames >"$out/fix.patch"
    [ "$try" -eq 1 ] || describe
    finish fixed
  fi
  echo "The checks failed:"
  tail -n 60 "$log"
  problem="$(printf 'Your change is in the checkout, and the checks fail with the output below. Mend it, and write opencode-answer.md again.\n%s' "$(failure)")"
done
finish failed
