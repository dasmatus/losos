# The encrypted data path of the mesh's Swarm (swarm-net.nix): the
# WireGuard device `losos-swarm` in the namespace of the daemon that is in
# the mesh (swarm-link.sh).
#
# The device is made on the host and then moved, so its UDP socket stays on
# the box's LAN port while the daemon sees only the device. The box's data
# path address is made from its public key (`fd` and the start of the key's
# SHA-256). Swarm tells every member the others' addresses, so the key a box
# shows on the port, unauthenticated, is taken only if it hashes to one of
# them: nobody on the LAN can put themselves on the overlay.
#
# The device is destroyed with the daemon's namespace, so each daemon start
# makes it again (modules/docker.nix).
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.docker;
  inherit (config.lososInternal.swarmNet) enable account;
  atBoot = cfg.mesh || config.lososInternal.swarmSide.live;
  # WireGuard on UDP, the public key on TCP. The same on every box: the
  # swarmnet plugin asks the others there.
  port = 4790;
  dir = "/run/losos-swarm-net";
  credential = "swarm-net-key";

  # The credential is hex; wg takes base64.
  private = ''
    private() { basenc -d --base16 <<<"$(tr a-f A-F <"$CREDENTIALS_DIRECTORY/${credential}")" | base64; }
  '';
  tools = [
    pkgs.coreutils
    pkgs.gnugrep
    pkgs.iproute2
    pkgs.util-linux
    pkgs.wireguard-tools
  ];

  # Answers one request with the public key and nothing else.
  show = pkgs.writeShellScript "losos-swarm-key-show" ''
    while IFS= read -r -t 5 line && [ -n "''${line%$'\r'}" ]; do :; done
    key=$(<${dir}/key)
    printf 'HTTP/1.0 200 OK\r\nContent-Type: text/plain\r\nContent-Length: %d\r\n\r\n%s\n' \
      "$((''${#key} + 1))" "$key"
  '';

  sandbox = {
    ProtectSystem = "strict";
    ProtectHome = true;
    PrivateTmp = true;
    ProtectControlGroups = true;
    ProtectKernelLogs = true;
    ProtectClock = true;
    NoNewPrivileges = true;
    LockPersonality = true;
    MemoryDenyWriteExecute = true;
    RestrictRealtime = true;
    SystemCallArchitectures = "native";
  };
in
{
  options.lososInternal.swarmNet = {
    enable = lib.mkOption {
      type = lib.types.bool;
      default = cfg.enable && (config.lososInternal.swarmSide.live || config.losos.backend.package != null);
      internal = true;
      description = "Whether the mesh's daemon has lososd beside it, which finds the data path's peers. An edge has no lososd.";
    };
    account = lib.mkOption {
      type = lib.types.str;
      default = "mesh";
      internal = true;
      description = "The account whose daemon is in the mesh's Swarm.";
    };
  };

  config = lib.mkIf enable {
    losos.credentials.entries.${credential} = {
      app = "mesh";
      description = "The key of this box's encrypted Swarm overlay traffic; its public half is the box's address there.";
      format = "hex-32";
      services = [
        "losos-swarm-key"
        "losos-swarm-link"
      ];
    };

    boot.kernelModules = [ "wireguard" ];

    # With Swarm's own two, manager and gossip. A box that starts the daemon
    # on demand opens the same while it runs (mesh-on-demand.nix). VXLAN's
    # stays shut: overlays go through the device.
    networking.firewall.allowedUDPPorts = lib.mkIf atBoot [
      7946
      port
    ];
    networking.firewall.allowedTCPPorts = lib.mkIf atBoot [
      2377
      7946
      port
    ];

    # The public key and the address, before the daemon and lososd ask.
    systemd.services.losos-swarm-key = {
      description = "This box's address on the Swarm data path";
      wantedBy = [ "multi-user.target" ];
      before = [
        "losos-docker-${account}.service"
        "lososd.service"
      ];
      after = [ "systemd-tmpfiles-setup.service" ];
      path = tools;
      script = ''
        set -euo pipefail
        ${private}
        key=$(private | wg pubkey)
        hash=$(base64 -d <<<"$key" | sha256sum)
        printf 'fd%s\n' "''${hash:0:30}" | sed 's/..../&:/g; s/:$//' >${dir}/address
        printf '%s\n' "$key" >${dir}/key
      '';
      serviceConfig = sandbox // {
        Type = "oneshot";
        RemainAfterExit = true;
        ReadWritePaths = [ dir ];
        PrivateNetwork = true;
      };
    };

    # Wanted by the daemon, so it runs again each time that comes up.
    systemd.services.losos-swarm-link = {
      description = "The encrypted Swarm data path in the ${account} Docker";
      requires = [ "losos-swarm-key.service" ];
      bindsTo = [ "losos-docker-${account}.service" ];
      after = [
        "losos-swarm-key.service"
        "losos-docker-${account}.service"
      ];
      environment = {
        ACCOUNT = account;
        PORT = toString port;
        LINK = "losos-swarm";
      };
      path = tools;
      script = ''
        set -euo pipefail
        ${private}
        ${builtins.readFile ./daemon-namespace.sh}
        ${builtins.readFile ./swarm-link.sh}
      '';
      serviceConfig = sandbox // {
        Type = "oneshot";
        Restart = "on-failure";
        RestartSec = 5;
        RestrictAddressFamilies = [
          "AF_NETLINK"
          "AF_UNIX"
          "AF_INET"
          "AF_INET6"
        ];
      };
    };

    systemd.sockets.losos-swarm-key-show = {
      description = "This box's public key for the Swarm data path";
      wantedBy = [ "sockets.target" ];
      socketConfig = {
        ListenStream = port;
        Accept = true;
        MaxConnections = 16;
        MaxConnectionsPerSource = 4;
        TriggerLimitBurst = 0;
      };
    };
    systemd.services."losos-swarm-key-show@" = {
      description = "Show the Swarm data path's public key";
      unitConfig.CollectMode = "inactive-or-failed";
      serviceConfig = sandbox // {
        ExecStart = show;
        StandardInput = "socket";
        StandardOutput = "socket";
        StandardError = "journal";
        DynamicUser = true;
        PrivateNetwork = true;
        PrivateDevices = true;
        CapabilityBoundingSet = "";
        RestrictAddressFamilies = "none";
        RestrictNamespaces = true;
        TimeoutStartSec = 10;
        # Longer than the swarmnet plugin waits for an answer.
        RuntimeMaxSec = 20;
      };
    };
  };
}
