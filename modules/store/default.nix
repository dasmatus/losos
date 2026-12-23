# The app store's installs (losos.store): the sync that turns lososd's records
# into MCP servers and services (store/sync.nix), what starts it, and what
# they need on the box. An MCP server is a Podman quadlet of the owner's, a
# service a stack on its account's Docker (modules/stacks.nix).
{
  config,
  lib,
  options,
  pkgs,
  ...
}:

let
  cfg = config.lososInternal.quadlets;
  storeCfg = config.losos.store;
  # The accounts a store service may run as on this build: the owner's, and
  # each sharing account while its side is open. MCPs stay with the owner.
  accounts = [
    "notshared"
  ]
  ++ lib.optional config.lososInternal.sharedSide "shared"
  ++ lib.optional config.lososInternal.kindasharedSide "kindashared";
  storeUserManagers = [ "user@${toString config.users.users.notshared.uid}.service" ];
  storeSync = import ./sync.nix {
    inherit
      pkgs
      lib
      config
      accounts
      ;
  };
  storeRefuse = tool: ''
    ${tool} -w -D INPUT ! -i lo -p tcp --dport ${toString storeCfg.mcpPorts.from}:${toString storeCfg.mcpPorts.to} -j REJECT --reject-with tcp-reset 2> /dev/null || true
    ${tool} -w -I INPUT ! -i lo -p tcp --dport ${toString storeCfg.mcpPorts.from}:${toString storeCfg.mcpPorts.to} -j REJECT --reject-with tcp-reset
  '';
in
{
  imports = [ ../stacks.nix ];

  # A configuration that imports modules/quadlets.nix on its own
  # (nix/tests/quadlets.nix) has no route folder and simply runs no store.
  # `? traefikDir` is not enough: config carries every declared sub-option
  # whether or not it has a value.
  config = lib.mkIf (storeCfg.enable && (options.lososInternal.apps.traefikDir.isDefined or false)) {
    virtualisation.podman.enable = true;

    lososInternal.store.syncScript = storeSync;

    # The account every MCP server runs as: a user manager from boot and a
    # range of sub-ids, unless the converted web UI above gave it both.
    users.users.notshared = lib.mkIf (!(cfg.enable && cfg.user == "notshared")) {
      linger = true;
      subUidRanges = lib.singleton {
        startUid = 200000;
        count = 65536;
      };
      subGidRanges = lib.singleton {
        startGid = 200000;
        count = 65536;
      };
    };

    systemd.tmpfiles.rules = [
      "d ${storeCfg.stateDir} 0755 root root -"
      "d ${storeCfg.stateDir}/installed 0755 root root -"
      "d ${storeCfg.stateDir}/credentials 0700 root root -"
      "d ${storeCfg.stateDir}/mcp 0755 root root -"
      "d ${storeCfg.stateDir}/services 0755 root root -"
      "d ${storeCfg.stateDir}/launchers 0755 root root -"
      "d ${storeCfg.quadletDir} 0755 root root -"
      "d ${storeCfg.dataDir} 0755 notshared notshared -"
      "d /var/lib/losos-podman 0755 root root -"
      "d /var/lib/losos-podman/notshared 0700 notshared notshared -"
      "d /var/lib/losos-podman/notshared/storage 0700 notshared notshared -"
    ];

    # The pool the generated units belong to, itself reachable from the
    # same multi-user.target the other quadlets use: `systemctl status
    # losos-store-quadlets.target` lists every store install.
    systemd.targets.losos-store-quadlets = {
      description = "Store-installed MCP servers, one quadlet each";
      wantedBy = [ "multi-user.target" ];
    };

    # The deploy of one store service (losos-stack). Swarm runs it from
    # then on, so there is nothing left of the unit but how it went. An
    # image that could not be fetched is tried again; a service that does
    # not work (3) is not.
    systemd.services."losos-store-stack@" = {
      description = "Deploy the store service %i";
      wants = [ "network-online.target" ];
      after = [
        "network-online.target"
        "losos-stacks-tidy.service"
      ];
      serviceConfig = {
        Type = "oneshot";
        Restart = "on-failure";
        RestartSec = 60;
        RestartPreventExitStatus = 3;
        TimeoutStartSec = "infinity";
      };
      scriptArgs = "%i";
      script = ''
        account=$(< "/var/lib/losos-stacks/held/store-$1/account")
        exec ${lib.getExe config.lososInternal.stacks.deploy} up "$account" "store-$1"
      '';
    };

    # A triggered path (lososd calls the script; the path unit catches a
    # record written some other way). Both run the same validation.
    systemd.services.losos-store-sync = {
      description = "Make the store's units and stacks from the records lososd wrote";
      wantedBy = [ "losos-store-quadlets.target" ];
      wants = storeUserManagers;
      after = [
        "network-online.target"
        "losos-stacks-tidy.service"
      ]
      ++ storeUserManagers;
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = lib.getExe storeSync;
      };
    };
    systemd.paths.losos-store-watch = {
      description = "Watch the store's installed records";
      wantedBy = [ "multi-user.target" ];
      pathConfig = {
        PathChanged = [
          "${storeCfg.stateDir}/installed"
          "${storeCfg.stateDir}/installed.json"
          "${storeCfg.stateDir}/store.json"
        ];
        Unit = "losos-store-sync.service";
      };
    };

    # The script lososd runs from its install/remove flow, and the paths
    # it passes to the MCP registry worker. No secret is ever an env var
    # here: values live in credential files and Swarm's secrets.
    systemd.services.lososd.environment = {
      LOSOS_STORE_SYNC_JOB = lib.getExe storeSync;
      LOSOS_STORE_STATE_DIR = storeCfg.stateDir;
      LOSOS_STORE_QUADLET_DIR = storeCfg.quadletDir;
      # lososd's own aggregate: `installed` is what an assistant's
      # store_installed_services tool lists.
      LOSOS_STORE_INSTALLED_FILE = "${storeCfg.stateDir}/store.json";
      LOSOS_STORE_INSTALLED_DIR = "${storeCfg.stateDir}/installed";
      LOSOS_STORE_MCP_DIR = "${storeCfg.stateDir}/mcp";
      LOSOS_STORE_SERVICES_DIR = "${storeCfg.stateDir}/services";
    };

    # An HTTP MCP listens on the host's network, so the firewall keeps
    # that range away from the LAN; the daemon reaches it on loopback.
    networking.firewall = lib.mkIf config.networking.firewall.enable {
      extraCommands = ''
        ${storeRefuse "iptables"}
        ${storeRefuse "ip6tables"}
      '';
      extraStopCommands = ''
        iptables -w -D INPUT ! -i lo -p tcp --dport ${toString storeCfg.mcpPorts.from}:${toString storeCfg.mcpPorts.to} -j REJECT --reject-with tcp-reset 2> /dev/null || true
        ip6tables -w -D INPUT ! -i lo -p tcp --dport ${toString storeCfg.mcpPorts.from}:${toString storeCfg.mcpPorts.to} -j REJECT --reject-with tcp-reset 2> /dev/null || true
      '';
    };

    assertions = [
      {
        assertion = storeCfg.mcpPorts.from <= storeCfg.mcpPorts.to && storeCfg.mcpPorts.from >= 1024;
        message = "losos.store.mcpPorts must start at 1024 or above, with `from` at most `to`.";
      }
      {
        assertion =
          storeCfg.mcpPorts.to < config.losos.apps.ports.from
          || storeCfg.mcpPorts.from > config.losos.apps.ports.to;
        message = "losos.store.mcpPorts overlaps the LAN range in losos.apps.ports.";
      }
      {
        assertion = lib.hasPrefix "/home/notshared/data/" storeCfg.dataDir;
        message = "losos.store.dataDir must be under notshared's persisted data domain.";
      }
      {
        # A store service runs on its account's Docker (store/service-stack.nix).
        assertion = config.losos.docker.enable;
        message = "losos.store needs losos.docker: store services run on Docker.";
      }
      {
        assertion =
          lib.all (image: lib.any (host: lib.hasPrefix "${host}/" image) storeCfg.allowedRegistries)
            [
              storeCfg.mcpRuntimes.npm
              storeCfg.mcpRuntimes.pip
              storeCfg.mcpRuntimes.cargo
            ];
        message = "an MCP runtime image is not from an allowlisted registry.";
      }
    ];
  };
}
