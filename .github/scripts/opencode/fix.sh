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

# Build flake outputs. A hash OpenCode could not know is a placeholder that
# Nix names in its error beside the real one; put that in and build again.
build() {
  local wanted got
  for _ in 1 2 3 4 5 6 7 8; do
    nix build --no-link --print-build-logs --keep-going "$@" >"$log" 2>&1 && return 0
    wanted="$(grep -oE 'specified: +sha256-[1-9]A{42}=' "$log" | head -n1 | grep -oE 'sha256-.*')"
    got="$(grep -F -A1 -- "$wanted" "$log" | grep -oE 'got: +sha256-[A-Za-z0-9+/]{43}=' | head -n1 | grep -oE 'sha256-.*')"
    if [ -z "$wanted" ] || [ -z "$got" ]; then return 1; fi
    grep -rlF --exclude-dir=.git -- "$wanted" . | xargs -r sed -i "s|$wanted|$got|g"
    git add -A
  done
  return 1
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

if [ -n "${TARGET:-}" ] && build "$TARGET"; then finish fine; fi
problem=""
[ -z "${TARGET:-}" ] || problem="$(printf 'Building it again fails with:\n%s' "$(tail -c 16000 "$log")")"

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
    finish fixed
  fi
  echo "The checks failed:"
  tail -n 60 "$log"
  problem="$(printf 'Your change is in the checkout, and the checks fail with the output below. Mend it, and write opencode-answer.md again.\n%s' "$(tail -c 16000 "$log")")"
done
finish failed
