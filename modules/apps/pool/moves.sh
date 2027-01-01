# losos-app-pool, part three (modules/apps/pool.nix): an app's files into
# its volume, and back. The app runs through the first copy and stops for
# the second, which takes only what changed since.

copy() { rsync -aHAXS --numeric-ids --delete "$1/" "$2/"; }
# The copy a running app is not stopped for. Files that come and go under it
# (23 and 24) are for the second copy to settle.
copy_running() {
  local code=0
  copy "$1" "$2" || code=$?
  ((code == 0 || code == 23 || code == 24))
}
bytes() { du -sxB1 "$1" | cut -f 1; }

# A volume for the app, noted before it is made. `$1` is its size in GiB.
make_volume() {
  local opts
  touch "$mark/made"
  opts=$(jq -c --arg size "$1G" '. + { Opts: { size: $size, copies: "3" } }' <<< "$(named)")
  driver Create "$opts" > /dev/null
}
has_volume() { driver Get "$(named)" > /dev/null 2>&1; }

# Before an app starts or changes: its folder is what it should be. A new
# app begins in the pool when there is one, and on this box when not.
prepare() {
  rm -f "$mark/resting"
  mend || { say "$key: its files are on boxes that do not answer"; return 1; }
  # A new version may work from the pool where the last one did not.
  [[ "$(phase)" != 'local' ]] || rm -rf "$mark"
  [[ -z "$(phase)" ]] || return 0
  [[ ! -d "$path" || -z "$(ls -A "$path")" ]] || return 0
  begin && return 0
  say "$key starts on this box"
  lift || return 1
  [[ -z "$(phase)" ]] || drop_volume
}
begin() {
  local size
  may_pool && size=$(room_for 0) && [[ -n "$size" ]] && name_volume || return 1
  set_phase new || return 1
  # One is there already on a box that was installed again.
  has_volume || make_volume "$size" || return 1
  [[ ! -d "$path" ]] || rmdir "$path"
  place || return 1
  if [[ -e "$mark/made" ]]; then
    chown notshared:notshared "$path" && chmod 0750 "$path" || return 1
  fi
  set_phase pooled && touch "$mark/made" || return 1
  say "$key keeps its files in the pool"
}

# Move an app that runs from this box's disk.
move() {
  local size at
  [[ -z "$(phase)" && -d "$path" && ! -L "$path" && ! -e "$run/$key.later" ]] || return 0
  may_pool && size=$(room_for "$(bytes "$path")") && [[ -n "$size" ]] || return 0
  name_volume || return 0
  if has_volume; then
    stay_local "the pool has files of this app from before the box was installed again"
    return 0
  fi
  set_phase copying || return 1
  # Nothing is stopped yet, so the next look at the apps tries again.
  make_volume "$size" || { drop_volume; return; }
  say "$key: copying its files to the pool"
  if ! { at=$(driver Mount "$(named)") && copy_running "$path" "$at" \
    && halt && copy "$path" "$at" && sync -f "$at" && mv "$path" "$old"; }; then
    say "$key: the copy did not work, and is tried again after the next start of the box"
    touch "$run/$key.later"
    drop_after_resume
    return
  fi
  set_phase trying && place || { back; return; }
  settle
}

# The folder is kept until the app has answered from the volume.
settle() {
  if [[ -d "$old" ]] && ! resume; then
    back
    return
  fi
  set_phase pooled || return 1
  rm -rf "$old" "$mark/halted"
  say "$key keeps its files in the pool"
}
back() {
  halt || true
  lift && mv "$old" "$path" && set_phase copying || return 1
  resume || say "$key did not start again"
  let_go || true
  driver Remove "$(named)" > /dev/null || true
  rm -f "$mark/made" "$mark/halted"
  stay_local "it did not work from the pool"
}

# Bring an app's files back to this box, whole, before the volume goes.
home() {
  local free
  mend || { say "$key: its files are on boxes that do not answer"; return 1; }
  [[ -n "$(phase)" && "$(phase)" != 'local' ]] || return 0
  # What the app wrote last must have reached the volume, or not all is here.
  if ! { place && flushed; }; then
    say "$key: its files are on boxes that do not answer"
    return 1
  fi
  free=$(df -B1 --output=avail "$parent" | tail -n 1)
  if (($(bytes "$path") + 2147483648 > free)); then
    say "${key#*-} needs more room than this box has free"
    return 1
  fi
  set_phase homing && mkdir -p "$new" || return 1
  copy_running "$path" "$new" && { [[ -e "$mark/resting" ]] || halt; } \
    && copy "$path" "$new" && sync -f "$new" || { mend; return 1; }
  set_phase home && finish_home
}
finish_home() {
  if [[ -d "$new" ]]; then
    lift && mv "$new" "$path" && sync "$parent" || return 1
  fi
  # Never the last copy.
  [[ -d "$path" ]] && ! mountpoint -q "$path" || return 1
  [[ ! -e "$mark/halted" ]] || resume || say "$key did not start again"
  drop_volume
  say "$key keeps its files on this box"
}

# The app was removed. Its files stay where they are, and let go of the
# disk they take on this box.
rest() {
  [[ "$(phase)" == pooled ]] || return 0
  touch "$mark/resting"
  lift && let_go
}
