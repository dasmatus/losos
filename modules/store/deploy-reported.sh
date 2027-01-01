# losos-store-stack@ (modules/store/deploy.nix) runs its deploy through this.

# Each write puts a new file there.
written_at() { stat -c '%i %.Y' "$1" 2> /dev/null || true; }

# file, then the command. Its last line on stderr is the one the owner reads
# (modules/stacks/deploy.sh); all of it goes on to the journal. A retry
# keeps the reason of the last try on the page until it is over. Whoever asks
# for something else meanwhile wrote the file again: what this start has to
# say is then no longer about what was asked, and the next one says it.
run_reported() {
  local file=$1 code=0 said asked
  shift
  ((${RETRIES:-0} > 0)) || report_deploy "$file" installing
  asked=$(written_at "$file")
  said=$(mktemp)
  { "$@" 2>&1 >&3 | tee "$said" >&2; code=${PIPESTATUS[0]}; } 3>&1
  if [[ "$(written_at "$file")" != "$asked" ]]; then
    :
  elif ((code == 0)); then
    report_deploy "$file" running
  else
    report_deploy "$file" failed \
      "$(sed -e '/^[[:space:]]*$/d' "$said" | tail -n 1 | cut -c 1-400 | sed 's/^losos-stack: //')"
  fi
  rm -f "$said"
  return "$code"
}
