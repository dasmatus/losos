# `cloud-tables FILE SQL`: what a question finds in one of LosOS Cloud's
# files of tables while the service has it open. Two engines must never have
# one file open at once, so SQLite is asked about a copy, made as the
# service's own account.
{ pkgs, losos-copy-db }:

pkgs.writeShellApplication {
  name = "cloud-tables";
  runtimeInputs = [
    losos-copy-db
    pkgs.coreutils
    pkgs.sqlite
  ];
  text = ''
    copy=$(mktemp -d)
    trap 'rm -rf "$copy"' EXIT
    losos-copy-db "/var/lib/losos-cloud/$1" "$copy/tables.db"
    sqlite3 "$copy/tables.db" "$2"
  '';
}
