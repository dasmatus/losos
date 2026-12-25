# copy_tables FROM TO NAME, for the backup's `prepare` hook
# (modules/backup.nix): a copy of one app's file of tables, made as the
# account that owns the file (nix/copy-db.nix).
#
# A damaged file is copied as it is, so the snapshot has all there is. That
# run keeps every older snapshot, since one of them may hold the last good
# copy, and ends as failed with a line that names the app. Any other trouble
# ends the run before a snapshot is made: a restore would delete a file its
# snapshot does not have.
''
  damaged=()
  copy_tables() {
    local copied=0
    echo "backup: copying $3"
    losos-copy-db "$1" "$2" || copied=$?
    if [ "$copied" = 3 ]; then
      damaged+=("$3")
      keep_last=unlimited
    elif [ "$copied" != 0 ]; then
      exit "$copied"
    fi
  }
  tell_damaged() {
    local app
    if [ "$1" != 0 ] || [ "''${#damaged[@]}" = 0 ]; then
      exit "$1"
    fi
    for app in "''${damaged[@]}"; do
      echo "The backup was made, but the file of $app is damaged. Older backups are kept." >&2
    done
    exit 1
  }
  finish() {
    local ended=$?
    on_close
    rm -rf "$stage"
    tell_damaged "$ended"
  }
  trap finish EXIT
''
