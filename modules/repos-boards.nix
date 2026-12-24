# LosOS Cloud's boards, taken into the issue tracker once
# (backend/src/forge/tracker/boards.rs): a board becomes a project, its
# columns the workflow, its cards issues, and a card that stood for a
# repository's issue moves that issue instead of making a second one.
# cloud.db is LosOS Cloud's, so a consistent copy is taken as its owner
# for losos-repos to read, and removed after.
# Once `boards/import.json` says complete this does nothing.
{
  pkgs,
  # The package with losos-repos.
  pkg,
  stateDir,
}:
pkgs.writeShellApplication {
  name = "losos-repos-boards-import";
  runtimeInputs = [
    pkgs.coreutils
    pkgs.gnugrep
    pkgs.util-linux
    pkgs.sqlite
    pkgs.bash
  ];
  text = ''
    db=/var/lib/losos-cloud/cloud.db
    out=${stateDir}/boards
    [ -f "$db" ] || exit 0
    install -d -m 0700 -o losos-repos -g losos-repos ${stateDir}
    # Root touches no path either account chose: each half works as its
    # own account, and the copy goes from one to the other by a pipe.
    as_owner() {
      setpriv --reuid "$(stat -c %u -- "$db")" --regid "$(stat -c %g -- "$db")" \
        --clear-groups --no-new-privs -- "$@"
    }
    as_repos() { runuser -u losos-repos -- "$@"; }
    if as_repos grep -qs '"complete": true' "$out/import.json"; then
      exit 0
    fi
    work=$(as_owner mktemp -d /var/tmp/losos-boards.XXXXXX)
    trap 'as_owner rm -rf -- "$work"; as_repos rm -f -- "$out/cloud.db"' EXIT
    # SQLite's own copy, as LosOS Cloud may be writing with SQLite.
    as_owner sqlite3 "$db" ".backup '$work/cloud.db'"
    as_repos mkdir -p -- "$out"
    # shellcheck disable=SC2016
    as_owner cat -- "$work/cloud.db" | as_repos bash -c 'cat > "$1"' - "$out/cloud.db"
    as_repos ${pkg}/bin/losos-repos import-boards \
      --state-dir ${stateDir} --from "$out/cloud.db" --report "$out/import.json"
  '';
}
