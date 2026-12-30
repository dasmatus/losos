# An edge gateway opens its Swarm to its own network
# (`losos.edgeGateway.cluster.openJoin`): every box that finds the gateway
# and shares with it joins as a worker, and nobody types an address or a
# token. Imported by modules/edge-mesh.nix, which starts the Swarm.
#
# `losos-mesh-open` keeps the file `POST /cluster/lan` answers from
# (edge/registrar/src/server/lan_swarm.rs): where the manager is, and the
# worker token. A gateway at home has its address from the router and may get
# another one, so without `advertiseAddr` the unit looks every minute, and
# after a change the Swarm starts again under the new address with its
# services kept. The boxes then ask again (docker/gateway-join.sh).
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.edgeGateway;
  on = cfg.enable && cfg.cluster.enable && cfg.cluster.openJoin;
  run = "/run/losos-mesh-open";
  atRest = import ./docker/edge-lock.nix { inherit pkgs; };
in
{
  options.losos.edgeGateway.cluster.openJoin = lib.mkOption {
    type = lib.types.bool;
    default = false;
    description = ''
      Let every box of this edge's own network that shares with it join its
      Swarm as a worker. Meant for a gateway at home or in an office, where
      modules/edge-gateway.nix turns it on, and never for an edge on the
      internet. losos.edgeGateway.cluster.advertiseAddr may stay empty then:
      the edge uses the address it has.
    '';
  };

  # Shell that sets `address` to where boxes reach the Swarm's manager.
  options.lososInternal.meshAddress = lib.mkOption {
    type = lib.types.str;
    internal = true;
    readOnly = true;
    default =
      if cfg.cluster.advertiseAddr != "" then
        "address=${lib.escapeShellArg cfg.cluster.advertiseAddr}"
      else
        ''
          address=$(${pkgs.iproute2}/bin/ip -4 -j route get 192.0.2.1 | ${pkgs.jq}/bin/jq -r '.[0].prefsrc // empty') || address=
          if [ -z "$address" ]; then
            echo "this edge has no address on its network yet" >&2
            exit 1
          fi
        '';
    description = "Shell that finds the address of the Swarm's manager.";
  };

  config = lib.mkIf on {
    assertions = [
      {
        assertion = cfg.lan.openEnrolment;
        message = ''
          losos.edgeGateway.cluster.openJoin requires losos.edgeGateway.lan.openEnrolment:
          the boxes of the network enrol by themselves before they join.
        '';
      }
    ];

    lososInternal.registrarArgs = [
      "--lan-swarm-file"
      "${run}/swarm.json"
    ];

    systemd.services.losos-mesh-open = {
      description = "Open this gateway's Swarm to the boxes of its network";
      after = [ "losos-mesh-swarm.service" ];
      requires = [ "losos-mesh-swarm.service" ];
      environment.DOCKER_HOST = "unix:///run/losos-docker/mesh/docker.sock";
      path = [
        config.systemd.package
        pkgs.coreutils
        pkgs.docker-client
        pkgs.jq
      ];
      script = ''
        set -euo pipefail
        ${atRest.unlock}
        ${config.lososInternal.meshAddress}
        has=$(docker info --format '{{.Swarm.NodeAddr}}')
        if [ "$has" != "$address" ]; then
          echo "this edge moved from $has to $address: its Swarm follows"
          # Docker takes no key when it starts a Swarm over. The minute's
          # pass of losos-mesh-window locks it again.
          docker swarm update --autolock=false >/dev/null
          docker swarm init --force-new-cluster \
            --advertise-addr "$address" --listen-addr 0.0.0.0:2377 >/dev/null
        fi
        docker swarm join-token -q worker |
          jq -R --arg address "$address:2377" '{ server_addr: $address, token: . }' >${run}/swarm.json.new
        mv ${run}/swarm.json.new ${run}/swarm.json
      '';
      serviceConfig = {
        Type = "oneshot";
        RuntimeDirectory = "losos-mesh-open";
        RuntimeDirectoryMode = "0700";
        RuntimeDirectoryPreserve = true;
        UMask = "0077";
        PrivateTmp = true;
        NoNewPrivileges = true;
      };
    };
    systemd.timers.losos-mesh-open = {
      wantedBy = [ "timers.target" ];
      timerConfig = {
        OnBootSec = "30s";
        OnUnitInactiveSec = "1min";
      };
    };
  };
}
