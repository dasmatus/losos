#!/usr/bin/env bash
# The job summary for the browser checks' videos: one fold per check file,
# open when one of its checks failed, listing each video with its check.
# Reads the index.json files admin-ui/app/tests/video.ts writes; a file
# without one (its process died before closing the browser) lists its
# videos by name alone.
#
#   OUT        the folder the collect step filled
#   NAME       the artifact's name
#   ZIP_URL    the artifact with every video
#   FAIL_URL   the first failed check's video, unzipped (may be empty)
#   FAIL_NAME  that video's path in the artifact
set -euo pipefail

escape() { sed -e 's/|/\\|/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g'; }

total=$(find "$OUT" -name '*.webm' | wc -l)
files=$(find "$OUT" -mindepth 1 -maxdepth 1 -type d ! -name .raw | wc -l)
{
  echo "### Videos of the browser checks ($NAME)"
  echo
  echo "$total videos from $files check files. [Download them all]($ZIP_URL)."
  if [ -n "${FAIL_URL:-}" ]; then
    echo "[Watch the first failed check]($FAIL_URL) (${FAIL_NAME#"$OUT"/}), in the browser."
  fi
  echo
} >> "$GITHUB_STEP_SUMMARY"

find "$OUT" -mindepth 1 -maxdepth 1 -type d ! -name .raw -printf '%f\n' | sort |
  while read -r file; do
    index="$OUT/$file/index.json"
    count=$(find "$OUT/$file" -name '*.webm' | wc -l)
    failed=0
    if [ -f "$index" ]; then
      failed=$(jq '[.[] | select(.failed)] | length' "$index")
    fi
    open=""
    state="all passed"
    if [ ! -f "$index" ]; then
      open=" open"
      state="stopped before it closed the browser"
    elif [ "$failed" -gt 0 ]; then
      open=" open"
      state="$failed of $count videos show a failed check"
    fi
    {
      echo "<details$open><summary>$file: $state</summary>"
      echo
      echo "| Video | Check | Outcome |"
      echo "| ----- | ----- | ------- |"
      if [ -f "$index" ]; then
        jq -r '.[] | [.video, .check, (if .failed then "**failed**" else "passed" end)] | @tsv' "$index" |
          while IFS=$'\t' read -r video check outcome; do
            echo "| \`$video\` | $(printf '%s' "$check" | escape) | $outcome |"
          done
      else
        find "$OUT/$file" -name '*.webm' -printf '%f\n' | sort |
          while read -r video; do echo "| \`$video\` | | unknown |"; done
      fi
      echo
      echo "</details>"
      echo
    } >> "$GITHUB_STEP_SUMMARY"
  done
