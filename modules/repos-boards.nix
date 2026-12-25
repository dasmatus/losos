# LosOS Cloud's boards, taken into the issue tracker once
# (backend/src/forge/tracker/boards.rs): a board becomes a project, its
# columns the workflow, its cards issues, and a card that stood for a
# repository's issue moves that issue instead of making a second one.
# cloud.db is LosOS Cloud's, which keeps it locked against SQLite while it
# runs, so losos-copy-db takes a consistent copy as the file's owner. It is
# for losos-repos to read, and removed after.
# Once `boards/import.json` says complete this does nothing.
{
  pkgs,
  # The package with losos-repos.
  pkg,
  # The package with losos-copy-db.
  copyDb,
  stateDir,
}:
pkgs.writeShellApplication {
  name = "losos-repos-boards-import";
  runtimeInputs = [
    pkgs.coreutils
    pkgs.gnugrep
    pkgs.util-linux
    pkgs.bash
    copyDb
  ];
  text = ''
    db=/var/lib/losos-cloud/cloud.db
    out=${stateDir}/boards
    [ -f "$db" ] || exit 0
    install -d -m 0700 -o losos-repos -g losos-repos ${stateDir}
    # Root touches no path losos-repos chose: that half works as its own
    # account, and is handed the copy already open.
    as_repos() { runuser -u losos-repos -- "$@"; }
    if as_repos grep -qs '"complete": true' "$out/import.json"; then
      exit 0
    fi
    work=$(mktemp -d /var/tmp/losos-boards.XXXXXX)
    # Reading it leaves files beside it, which would spoil the next copy.
    clear_copy() { as_repos rm -f -- "$out"/cloud.db{,-shm,-wal}; }
    trap 'rm -rf -- "$work"; clear_copy' EXIT
    losos-copy-db "$db" "$work/cloud.db"
    as_repos mkdir -p -- "$out"
    clear_copy
    # shellcheck disable=SC2016
    as_repos bash -c 'cat > "$1"' - "$out/cloud.db" < "$work/cloud.db"
    as_repos ${pkg}/bin/losos-repos import-boards \
      --state-dir ${stateDir} --from "$out/cloud.db" --report "$out/import.json"
  '';
}
