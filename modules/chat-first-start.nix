# LosOS Chat's first start, on a slow box or cut short. Imported by
# modules/chat.nix.
#
# Synapse writes a new database script by script and records the schema's
# version only after the last one. Killed in between (systemd's 90 s start
# limit on a busy two-core box, a power cut), it leaves tables with no
# version, takes them for a new database at every later start and fails on
# the first table that is already there. So the start gets the time it
# needs, and a database with no version is set aside before Synapse opens
# it. Nothing is lost with it: Synapse serves nobody before that version is
# written.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  setAside = pkgs.writeShellApplication {
    name = "losos-chat-first-start";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.sqlite
    ];
    text = ''
      # In Synapse's own folder, as its user. A database this cannot read is
      # left as it is, for Synapse to report.
      [ -s homeserver.db ] || exit 0
      versions=$(sqlite3 homeserver.db "SELECT count(*) FROM schema_version" 2>/dev/null) || exit 0
      [ "$versions" = 0 ] || exit 0
      echo "losos-chat: the first start never finished, making the database again"
      for part in "" -wal -shm; do
        rm -f "homeserver.db.unfinished$part"
        if [ -e "homeserver.db$part" ]; then
          mv "homeserver.db$part" "homeserver.db.unfinished$part"
        fi
      done
    '';
  };
in
{
  config = lib.mkIf config.lososInternal.chat {
    systemd.services.losos-chat.serviceConfig = {
      ExecStartPre = lib.getExe setAside;
      TimeoutStartSec = "15min";
    };
  };
}
