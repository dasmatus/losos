# Log limits, on the box and on an edge: losos-project/common's log-caps
# module (losos.common.logCaps) with LosOS's values.
#
# Nobody reads these logs on a box with no shell, and nobody would notice
# them fill the disk either: /var is on /persist, which is also /nix, so a
# log that grows without end ends as a 03:00 rebuild with no room to build.
# Every log either machine writes is capped here, or by the program that
# writes it:
#
#   journal         Most services log only to it. Capped at
#                   losos.logs.journalMaxUse and a month.
#   pod logs        The apps write to stdout, which the local k3s kubelet
#                   keeps under /var/log/pods: three files of 10 MiB per
#                   container. Docker Swarm containers use the daemon's
#                   json-file driver limits.
#   nginx           /var/log/nginx/*.log, rotated by nixpkgs' own rule
#                   weekly; this adds a size bound for a busy week.
#   lososd          audit.log (one line per admin call), moderation.log
#                   and rebuild.log (every Apply appends a whole
#                   nixos-rebuild) are lososd's
#                   own; rotated at 10 MiB, three kept.
#   nix             A compressed build log per derivation built on the
#                   machine, under /nix/var/log/nix/drvs. The garbage
#                   collector leaves them, so they are cleaned after 30 days.
#
# Capped by the program itself, left alone here: the local k3s cluster writes
# its kubelet and containerd logs to files it rotates, Docker manages the
# Swarm daemon/container log rotation, libvirt's virtlogd rotates the Lab's
# guest logs, and the edge's coin daemons are set in modules/edge.nix
# (bitcoind to the journal only, the Monero wallet service at 10 MiB a file,
# two old ones kept).
#
# Imported by both `install` and nixosModules.edge.
{ config, lib, ... }:

let
  # lososd's own files, while it is part of the system.
  lososd = config.losos.backend.package != null;
in
{
  imports = [ "${import ../nix/common.nix}/modules/log-caps" ];

  losos.common.logCaps = {
    enable = true;
    journal.maxUse = config.losos.logs.journalMaxUse;
    files = lib.mkIf lososd {
      # lososd opens audit.log for each line it writes and creates it 0600
      # when it is missing, so a plain rename is enough and no line is lost.
      losos-audit.path = "/var/lib/losos/audit.log";
      # The moderators' log (backend/src/moderation.rs) is opened per line
      # too, created 0600; the Moderation pane reads the current file only.
      losos-moderation.path = "/var/lib/losos/moderation.log";
      # A rebuild unit holds rebuild.log open in append mode for as long as
      # it runs, so the file is copied and truncated in place.
      losos-rebuild = {
        path = "/var/lib/losos/rebuild.log";
        copytruncate = true;
      };
    };
  };
}
