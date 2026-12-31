# The boxes behind one edge gateway share their storage without a pairing
# code (losos.sharingLocally, handbook in-depth/docker-volumes).
#
# Every minute this unit gives the gateway lososd found (gateway-join.nix)
# this box's name, port and public key, and gets those of the other boxes
# there (edge/registrar/src/pool.rs). hivemind then keeps copies of their
# volumes and they keep this box's. Only volumes their own box seals go to
# such a box: a box paired by a code can be trusted with more, and what a
# gateway says never undoes a pairing.
#
# When the owner turns sharing off, the unit that stops with it takes this box off the
# gateway's list, so the others do not count on it. A shutdown keeps it on.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (config) losos;
  edge = losos.edgeGateway;
  side = config.lososInternal.swarmSide;
  on = side.local && side.hivemind && !losos.edgeless;
  note = "/run/losos/swarm-gateway.env";
  pool = pkgs.writeShellApplication {
    name = "losos-storage-pool";
    runtimeInputs = [
      losos.hivemind.package
      pkgs.coreutils
      pkgs.curl
      pkgs.jq
    ];
    text = builtins.readFile ./storage-pool.sh;
  };
  common = {
    environment = {
      BOX = edge.applianceId;
      HOSTNAME = edge.hostname;
      TOKEN_FILE = toString edge.tokenFile;
    };
    serviceConfig = {
      Type = "oneshot";
      RuntimeDirectoryMode = "0700";
      UMask = "0077";
      PrivateTmp = true;
      NoNewPrivileges = true;
    };
  };
in
{
  config = lib.mkIf on {
    systemd.timers.losos-storage-pool = {
      wantedBy = [ "timers.target" ];
      timerConfig = {
        OnBootSec = "1min";
        OnUnitInactiveSec = "1min";
      };
    };
    systemd.services.losos-storage-pool = lib.recursiveUpdate common {
      description = "Share storage with the other boxes of this network's edge gateway";
      after = [
        "losos-hivemind.service"
        "losos-swarm-gateway.service"
      ];
      # Not before lososd has looked for a gateway once.
      unitConfig.ConditionPathExists = note;
      serviceConfig = {
        ExecStart = lib.getExe pool;
        EnvironmentFile = note;
        RuntimeDirectory = "losos-storage-pool";
      };
    };

    systemd.services.losos-storage-pool-leave = lib.recursiveUpdate common {
      description = "Leave the storage pool when sharing is turned off";
      wantedBy = [ "multi-user.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      # A new address of the script or the gateway is no reason to leave.
      restartIfChanged = false;
      serviceConfig = {
        RemainAfterExit = true;
        ExecStart = "${pkgs.coreutils}/bin/true";
        # The system this box is about to run tells a shutdown from an owner
        # who turned sharing off (swarm-side.nix).
        ExecStop = pkgs.writeShellScript "losos-storage-pool-leave" ''
          next=''${LOSOS_NEXT_SYSTEM:-/nix/var/nix/profiles/system}
          if [ ! -e "$next/etc" ] || [ -e "$next/etc/losos/storage-pool" ]; then
            exit 0
          fi
          [ -e ${note} ] || exit 0
          set -a
          . ${note}
          exec ${lib.getExe pool} leave
        '';
        RuntimeDirectory = "losos-storage-pool-leave";
        TimeoutStopSec = 40;
      };
    };

    environment.etc."losos/storage-pool".text = "on\n";
  };
}
