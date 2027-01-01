#!/usr/bin/env bash
# losos-opencode PROMPT: ask OpenCode's free models in turn, in the current
# directory, until one answers. Prints the end of what it said. A model that
# is over its limit ends with 75 (modules/repair/limit.ts) and the next one is
# asked. Exits 75 when none answered.
#
#   MODEL=provider/model   asked before the others
#   MINUTES=40             the longest one model may take
#   ANSWERED=FILE          gets the name of the model that answered
set -uo pipefail

export OPENCODE_DISABLE_PROJECT_CONFIG=1 OPENCODE_DISABLE_AUTOUPDATE=1
export OPENCODE_DISABLE_CLAUDE_CODE_SKILLS=1 OPENCODE_DISABLE_EXTERNAL_SKILLS=1

said="$(mktemp)"
for model in ${MODEL:-} opencode/big-pickle opencode/deepseek-v4.1-flash-free opencode/hy4-flash-free; do
  echo "Asking $model" >&2
  timeout "${MINUTES:-40}m" opencode run --auto --model "$model" "$1" </dev/null >"$said" 2>&1
  status=$?
  tail -n 40 "$said"
  if [ "$status" -eq 0 ]; then
    [ -z "${ANSWERED:-}" ] || echo "$model" >"$ANSWERED"
    exit 0
  fi
  echo "::warning::$model gave no answer (exit $status)." >&2
done
exit 75
