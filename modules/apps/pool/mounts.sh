# losos-app-pool, part two (modules/apps/pool.nix): the volume over the
# app's folder. While it is not there the folder is not either, so Swarm
# refuses to start the app and tries again, and never starts it empty.

# Whether the folder shows the volume, and not one the driver has given up.
in_place() {
  local volume
  volume="$volumes/$(cat "$mark/volume" 2> /dev/null)"
  mountpoint -q "$path" && mountpoint -q "$volume" \
    && [[ "$(stat -c %d "$path")" == "$(stat -c %d "$volume")" ]]
}

# Mount the volume and put it over the folder. The account owns the folders
# above it, so what is mounted on is the folder that was looked at, by
# being in it, and never where a link leads.
place() {
  local at
  in_place && return 0
  # What a volume service that died left here would hold the disk.
  ! mountpoint -q "$path" || umount -l "$path"
  at=$(driver Mount "$(named)") || return 1
  [[ -n "$at" ]] || return 1
  [[ -d "$parent" ]] || install -d -o notshared -g notshared -m 0750 "$parent"
  [[ -d "$path" ]] || mkdir -m 0700 "$path"
  (
    cd "$path" || exit 1
    if [[ "$(readlink /proc/self/cwd)" != "$path" || -n "$(ls -A)" ]]; then
      say "$path is not an empty folder"
      exit 1
    fi
    mount --no-canonicalize --bind "$at" .
  )
}

# Whether everything written is in the volume. A flush waits for as long as
# too few boxes answer, and nothing can end it: past its time it is left.
flushed() {
  local try flush
  for ((try = 0; try < 12; try++)); do
    [[ "$(driver Get "$(named)")" == stalled ]] || break
    sleep 5
  done
  ((try < 12)) || return 1
  sync -f "$path" < /dev/null > /dev/null 2>&1 6>&- &
  flush=$!
  for ((try = 0; try < 120; try++)); do
    kill -0 "$flush" 2> /dev/null || { wait "$flush"; return; }
    sleep 1
  done
  return 1
}

# Take the volume off the folder, and the folder with it.
lift() {
  local try
  for try in 1 2 3 4 5 6; do
    mountpoint -q "$path" || break
    umount "$path" 2> /dev/null && break
    ((try < 6)) || umount -l "$path"
    sleep 1
  done
  [[ ! -d "$path" ]] || rmdir "$path"
}
let_go() { driver Unmount "$(named)" > /dev/null; }

# Stop the app and start it again. The note outlives a power cut, after
# which `mend` starts it.
halt() {
  touch "$mark/halted"
  losos-stack halt notshared "$key"
}
resume() {
  losos-stack resume notshared "$key" || return 1
  rm -f "$mark/halted"
}

# Give the volume up: it holds nothing, or nothing that is still needed.
drop_volume() {
  let_go || true
  [[ ! -e "$mark/made" ]] || driver Remove "$(named)" > /dev/null \
    || say "$key: its volume is left on the other boxes"
  rm -rf "$mark"
}

# Finish or take back what was cut short, and see that a pooled app has its
# files. Nothing to do is the usual case.
mend() {
  case "$(phase)" in
    "" | 'local') return 0 ;;
    new)
      lift && drop_volume
      return
      ;;
    copying)
      [[ -d "$path" || ! -d "$old" ]] || mv "$old" "$path"
      drop_after_resume
      return
      ;;
    homing)
      rm -rf "$new"
      set_phase pooled || return 1
      ;;
    home)
      finish_home
      return
      ;;
  esac
  [[ ! -e "$mark/resting" ]] || return 0
  [[ "$(phase)" != pooled ]] || rm -rf "$old"
  if ! in_place; then
    # Its containers still hold the mount that was lost.
    ! mountpoint -q "$path" || halt || true
    place || return 1
    say "$key has its files again"
  fi
  [[ "$(phase)" != trying ]] || { settle; return; }
  [[ ! -e "$mark/halted" ]] || resume
}
# At boot Docker waits for this, so it asks Docker nothing: the files are
# put in place, and `mend` does the rest once the box is up.
early() {
  case "$(phase)" in
    trying | pooled | homing) [[ -e "$mark/resting" ]] || place ;;
    copying) [[ -d "$path" || ! -d "$old" ]] || mv "$old" "$path" ;;
  esac
}
drop_after_resume() {
  [[ ! -e "$mark/halted" ]] || resume || return 1
  drop_volume
}
