# `cloud-tables FILE SQL`: what a question finds in one of LosOS Cloud's
# files of tables while the service has it open. Two engines must never have
# one file open at once, so SQLite is asked about a copy losos-db makes.
{ pkgs, losos-db }:

pkgs.writeShellApplication {
  name = "cloud-tables";
  runtimeInputs = [
    losos-db
    pkgs.coreutils
    pkgs.sqlite
  ];
  text = ''
    copy=$(mktemp -d)
    trap 'rm -rf "$copy"' EXIT
    losos-db copy "/var/lib/losos-cloud/$1" "$copy/tables.db"
    sqlite3 "$copy/tables.db" "$2"
  '';
}
