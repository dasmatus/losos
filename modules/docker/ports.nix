# The ports containers publish, open on the box's firewall by themselves
# (losos.docker.openPorts, backend/docker-ports).
#
# pasta already carries a published port out to the box, where the firewall
# used to refuse it. Rootless Docker cannot change that firewall, nor can
# anything inside it, so the work has two halves:
#
#   the plugin  a managed Docker plugin in each account's Docker. It tells
#               the gate which ports are published and can do nothing else.
#   the gate    losos-docker-ports, root on the box. It opens a port only
#               while that account's Docker, and nobody else, listens on it,
#               so no container can open the box's own services. A plugin or
#               a daemon that goes takes its ports along.
#
# The gate writes one chain, losos-docker-ports. nixos-fw sends the packets
# of the LAN through it, and no others: the ranges here are lan-only.nix's.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.docker;
  package = import ../../nix/docker-ports.nix { inherit pkgs; };
  plugin = import ../../nix/docker-ports-plugin.nix { inherit pkgs package; };

  accounts = map (lib.removePrefix "docker-") (
    lib.filter (lib.hasPrefix "docker-") (lib.attrNames config.users.users)
  );
  # Whoever manages an edge's Swarm decides what it publishes on every box in
  # it. That is not the owner, so those ports stay shut. The tunnel is what
  # makes a mesh box ask an edge for its Swarm (modules/cluster.nix).
  strangers =
    account:
    account == "mesh" && config.losos.cluster.enable && config.losos.edgeGateway.tunnel.enable;
  open = lib.filter (account: !strangers account) (
    lib.optionals (cfg.openPorts && config.networking.firewall.enable) accounts
  );
  run = "/run/losos-docker-ports";

  lan = [
    "10.0.0.0/8"
    "172.16.0.0/12"
    "192.168.0.0/16"
  ];
  jump = range: "nixos-fw -s ${range} -j losos-docker-ports";

  # Brings an account's Docker to the plugin of this build, or to none.
  install =
    account:
    let
      context = plugin account;
      wanted = lib.optionalString (lib.elem account open) (
        "losos/ports:" + builtins.substring 0 32 (baseNameOf (builtins.unsafeDiscardStringContext context))
      );
    in
    pkgs.writeShellScript "losos-docker-ports-plugin" ''
      set -eu
      export DOCKER_HOST=unix:///run/losos-docker/${account}/docker.sock
      ${import ./wait.nix pkgs}
      wanted=${wanted}
      found=
      plugins=$(docker plugin ls --no-trunc --format '{{.Name}} {{.Enabled}}')
      while read -r name enabled; do
        case "$name" in
          "$wanted") found=$enabled ;;
          losos/ports:*) docker plugin rm --force "$name" ;;
        esac
      done <<<"$plugins"
      [ -n "$wanted" ] || exit 0
      [ -n "$found" ] || docker plugin create "$wanted" ${lib.optionalString (wanted != "") context}
      [ "$found" = true ] || docker plugin enable "$wanted"
    '';
in
{
  options.losos.docker.openPorts = lib.mkOption {
    type = lib.types.bool;
    default = true;
    description = ''
      Open the box's firewall to the LAN for each port a container or a Swarm
      service publishes, and close it again when the port is no longer
      published. A port published on 127.0.0.1 stays on the box, and so does
      every port of a Swarm the box joined through an edge. Off, the firewall
      refuses published ports.
    '';
  };

  config = lib.mkIf cfg.enable {
    # rootlesskit shows a daemon the folders of /run that are there when it
    # starts, so these come first. The set-group-id bit gives the gate's
    # socket to the daemon's group.
    systemd.tmpfiles.rules = [
      "d ${run} 0755 root root - -"
    ]
    ++ map (account: "d ${run}/${account} 2750 root docker-${account} - -") accounts;

    systemd.services = lib.mkMerge [
      (lib.mkIf (open != [ ]) {
        losos-docker-ports = {
          description = "Opens the firewall for the ports containers publish";
          wantedBy = [ "multi-user.target" ];
          after = [ "firewall.service" ];
          path = [ pkgs.iptables ];
          serviceConfig = {
            ExecStart = "${package}/bin/losos-docker-ports gate ${lib.escapeShellArgs open}";
            # However it ends, no port stays open behind it.
            ExecStopPost = "-${pkgs.iptables}/bin/iptables --wait --flush losos-docker-ports";
            Restart = "always";
            RestartSec = 2;
            CapabilityBoundingSet = [
              "CAP_NET_ADMIN"
              "CAP_NET_RAW"
            ];
            NoNewPrivileges = true;
            ProtectSystem = "strict";
            # Its sockets, and the lock iptables takes.
            ReadWritePaths = [ "/run" ];
            ProtectHome = true;
            PrivateTmp = true;
            PrivateDevices = true;
            ProtectClock = true;
            ProtectControlGroups = true;
            ProtectHostname = true;
            ProtectKernelLogs = true;
            ProtectKernelModules = true;
            ProtectKernelTunables = true;
            RestrictAddressFamilies = [
              "AF_UNIX"
              "AF_INET"
              "AF_NETLINK"
            ];
            RestrictNamespaces = true;
            RestrictRealtime = true;
            RestrictSUIDSGID = true;
            LockPersonality = true;
            MemoryDenyWriteExecute = true;
            SystemCallArchitectures = "native";
            MemoryMax = "64M";
          };
        };
      })
      (lib.listToAttrs (
        map (account: {
          name = "losos-docker-ports-plugin-${account}";
          value = {
            description = "The Docker plugin of ${account} that reports published ports";
            # After every start of the daemon: its own unit takes no start
            # steps (swarm-unit.nix).
            bindsTo = [ "losos-docker-${account}.service" ];
            after = [
              "losos-docker-${account}.service"
              "losos-docker-ports.service"
            ];
            path = [
              pkgs.coreutils
              pkgs.docker-client
            ];
            serviceConfig = {
              Type = "oneshot";
              RemainAfterExit = true;
              ExecStart = install account;
              User = "docker-${account}";
              Group = "docker-${account}";
              Restart = "on-failure";
              RestartSec = 10;
              TimeoutStartSec = "15min";
              CapabilityBoundingSet = "";
              NoNewPrivileges = true;
              PrivateNetwork = true;
              RestrictAddressFamilies = [ "AF_UNIX" ];
            };
          };
        }) accounts
      ))
      (lib.listToAttrs (
        map (account: {
          name = "losos-docker-${account}";
          value.wants = [ "losos-docker-ports-plugin-${account}.service" ];
        }) accounts
      ))
    ];

    # The chain is made once and left alone after that: a firewall that is
    # loaded again keeps what the gate put there.
    networking.firewall = lib.mkIf (open != [ ] && config.networking.firewall.enable) {
      extraCommands = ''
        iptables -w -N losos-docker-ports 2>/dev/null || true
      ''
      + lib.concatMapStrings (range: ''
        iptables -w -D ${jump range} 2>/dev/null || true
        iptables -w -I ${jump range}
      '') lan;
      extraStopCommands = lib.concatMapStrings (range: ''
        iptables -w -D ${jump range} 2>/dev/null || true
      '') lan;
    };
  };
}
