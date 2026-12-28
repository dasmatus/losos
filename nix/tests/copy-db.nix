# nixos-test-vms config for losos-copy-db (nix/copy-db.nix), which root runs
# to copy a service's tables for the backup.
#
#   1. The copy holds the rows, and the file and its owner stay as they were.
#   2. The owner's half is handed nothing of root's environment, where the
#      backup keeps the bucket's keys. A stand-in for losos-db, which writes
#      its own environment down as the copy, shows what it was handed.
#   3. A file root owns is refused, and so is one SQLite has open.
{ pkgs }:
let
  packages = import ../packages.nix { inherit pkgs; };
  told = packages.losos-copy-db.override {
    losos-db = pkgs.writeShellScriptBin "losos-db" ''
      { id -u; env; } > "$3"
    '';
  };
in
pkgs.testers.nixosTest {
  name = "losos-copy-db";

  nodes.machine = {
    environment.systemPackages = [
      packages.losos-copy-db
      pkgs.sqlite
    ];
    users.groups.tables.gid = 1003;
    users.users.tables = {
      isSystemUser = true;
      uid = 1003;
      group = "tables";
    };
    systemd.tmpfiles.rules = [ "d /var/lib/tables 0700 tables tables - -" ];
  };

  testScript = ''
    DB = "/var/lib/tables/git.db"
    machine.wait_for_unit("multi-user.target")
    make = "pragma journal_mode=wal; create table notes (body text); insert into notes values ('kept');"
    machine.succeed(f"runuser -u tables -- sqlite3 {DB} \"{make}\"")

    with subtest("the copy holds the rows and the file keeps its owner"):
        machine.succeed(f"losos-copy-db {DB} /root/copy.db")
        rows = machine.succeed("sqlite3 /root/copy.db 'select body from notes'").strip()
        assert rows == "kept", rows
        owner = machine.succeed(f"stat -c %u {DB} /var/lib/tables/*").split()
        assert set(owner) == {"1003"}, owner

    with subtest("the owner is handed none of the backup's keys"):
        machine.succeed(
            "AWS_SECRET_ACCESS_KEY=secret-key RESTIC_PASSWORD=secret-code RESTIC_REST_PASSWORD=secret-door "
            f"CREDENTIALS_DIRECTORY=/run/secret ${told}/bin/losos-copy-db {DB} /root/told"
        )
        told = machine.succeed("cat /root/told")
        assert told.startswith("1003\n"), told
        assert "PATH=" in told, told
        for name in ("secret", "AWS_", "RESTIC_", "CREDENTIALS_"):
            assert name not in told, told

    with subtest("a file of root's, or one SQLite has open, is refused"):
        machine.succeed("sqlite3 /root/own.db 'create table mine (body text);'")
        machine.fail("losos-copy-db /root/own.db /root/out.db")
        machine.succeed(
            f"systemd-run --unit=holder --uid=tables ${pkgs.bash}/bin/bash -c "
            f"\"(echo 'select * from notes;'; ${pkgs.coreutils}/bin/sleep 600) | ${pkgs.sqlite}/bin/sqlite3 {DB}\""
        )
        machine.wait_until_succeeds("grep -q ' READ ' /proc/locks", timeout=60)
        machine.fail(f"losos-copy-db {DB} /root/out.db")
        machine.succeed("systemctl stop holder")
        machine.succeed(f"losos-copy-db {DB} /root/out.db")
  '';
}
