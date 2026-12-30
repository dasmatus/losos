# A box that shares with its own network joins the Swarm of the edge gateway
# there, as a worker (losos.sharingLocally, swarm-side.nix).
#
# lososd looks for gateways anyway and leaves the address of the one it found
# in /run/losos/swarm-gateway.env (backend/src/docker/gateway_note.rs). This
# unit asks that gateway for its Swarm, joins, and writes "here" or "none"
# to /run/losos/swarm-gateway. lososd waits for that answer before it starts
# or joins a Swarm of the paired boxes (hive/standing.rs).
#
# A Swarm of the boxes' own that is in use when a gateway first appears stays
# as it is: only a box alone in an empty one moves (gateway-join.sh).
{
  config,
  lib,
  pkgs,
  ...
}:
let
  edge = config.losos.edgeGateway;
  on = config.lososInternal.swarmSide.local && !config.losos.edgeless;
  note = "/run/losos/swarm-gateway.env";
  answer = "/run/losos/swarm-gateway";
in
{
  config = lib.mkIf on {
    systemd.services.lososd.environment = {
      LOSOS_SWARM_GATEWAY_NOTE = note;
      LOSOS_SWARM_GATEWAY_FILE = answer;
    };

    # lososd writes the note and does not make the folder.
    systemd.tmpfiles.rules = [ "d /run/losos 0755 root root -" ];

    systemd.paths.losos-swarm-gateway = {
      description = "Follow the edge gateway lososd found";
      wantedBy = [ "multi-user.target" ];
      pathConfig.PathChanged = note;
    };
    systemd.timers.losos-swarm-gateway = {
      wantedBy = [ "timers.target" ];
      timerConfig = {
        OnBootSec = "1min";
        OnUnitInactiveSec = "1min";
      };
    };
    systemd.services.losos-swarm-gateway = {
      description = "Join the Swarm of this network's edge gateway";
      after = [
        "losos-docker-mesh.service"
        "losos-swarm-key.service"
      ];
      # Not before lososd has looked for a gateway once.
      unitConfig.ConditionPathExists = note;
      environment = {
        DOCKER_HOST = "unix:///run/losos-docker/mesh/docker.sock";
        ANSWER = answer;
        BOX = edge.applianceId;
        HOSTNAME = edge.hostname;
        TOKEN_FILE = toString edge.tokenFile;
      };
      path = [
        config.systemd.package
        pkgs.coreutils
        pkgs.curl
        pkgs.gawk
        pkgs.docker-client
        pkgs.gnugrep
        pkgs.iproute2
        pkgs.jq
        pkgs.nftables
        pkgs.util-linux
      ];
      script = ''
        ${import ./wait.nix pkgs}
        ${builtins.readFile ./daemon-namespace.sh}
        ${builtins.readFile ./gateway-moved.sh}
        ${builtins.readFile ./gateway-join.sh}
      '';
      serviceConfig = {
        Type = "oneshot";
        EnvironmentFile = note;
        RuntimeDirectory = "losos-swarm-gateway";
        RuntimeDirectoryMode = "0700";
        UMask = "0077";
        PrivateTmp = true;
        NoNewPrivileges = true;
      };
    };
  };
}
