# losos-store-sync: the store's records as what runs. lososd writes
# `store.json` and one `installed/<id>.json` per install; this turns each MCP
# server into a rootless .container file of its own (sync/mcp.sh) and each
# service into a stack on its account's Docker (service-stack.nix).
#
# The records are DATA, not code. Every field that reaches a unit or a stack
# is revalidated by record.jq; a record an unprivileged account could edit is
# refused outright, and this root-run unit is the only writer of the
# credentials folder. This box's paths and limits go straight into the
# script, and nothing is derived from the network.
{
  pkgs,
  lib,
  config,
  accounts,
}:
let
  cfg = config.losos.store;
  podman = import ./mcp-podman.nix { inherit pkgs config; };
  settings = ''
    state="''${LOSOS_STORE_DIR:-${cfg.stateDir}}"
    qdir="''${LOSOS_STORE_QUADLET_DIR:-${cfg.quadletDir}}"
    udir="''${LOSOS_STORE_UNIT_DIR:-/run/systemd/system}"
    stacks="''${LOSOS_STORE_STACKS_DIR:-/var/lib/losos-stacks/held}"
    dry="''${LOSOS_STORE_DRY_RUN:-0}"
    trustUid="''${LOSOS_STORE_TRUST_UID:-0}"
    dataDir="''${LOSOS_STORE_DATA_DIR:-${cfg.dataDir}}"
    homeRoot="''${LOSOS_STORE_HOME_ROOT:-/home}"
    # A stdio MCP's socket lives under /run/losos-store/<id>, not the
    # account's /run/user: lososd, which calls the tools, runs with
    # ProtectHome=true, and that hides every /run/user directory from it.
    socketRoot="''${LOSOS_STORE_SOCKET_DIR:-/run/losos-store}"
    traefikDir="''${LOSOS_STORE_TRAEFIK_DIR:-${config.lososInternal.apps.traefikDir}}"
    registries=${lib.escapeShellArg (lib.concatStringsSep " " cfg.allowedRegistries)}
    accounts=${lib.escapeShellArg (builtins.toJSON accounts)}
    mcpFrom=${toString cfg.mcpPorts.from} mcpTo=${toString cfg.mcpPorts.to}
    appsFrom=${toString config.losos.apps.ports.from} appsTo=${toString config.losos.apps.ports.to}
    npmImage=${lib.escapeShellArg cfg.mcpRuntimes.npm}
    pipImage=${lib.escapeShellArg cfg.mcpRuntimes.pip}
    cargoImage=${lib.escapeShellArg cfg.mcpRuntimes.cargo}
    ownerUid=${toString config.users.users.notshared.uid}
    socat=${pkgs.socat}/bin/socat
    recordJq=${./record.jq} manifestJq=${./manifest.jq} mcpServiceJq=${./mcp-service.jq}
    quadletJq=${podman.generator} serviceLines=${podman.service}
  '';
in
pkgs.writeShellApplication {
  name = "losos-store-sync";
  runtimeInputs = [
    pkgs.coreutils
    pkgs.findutils
    pkgs.gnugrep
    pkgs.gnused
    pkgs.jq
    config.systemd.package
    pkgs.util-linux
    config.lososInternal.stacks.deploy
    config.lososInternal.appPool.tool
    (import ./service-stack.nix { inherit pkgs lib config; })
  ];
  text = lib.concatStringsSep "\n" [
    settings
    "hold_files() {\n${config.lososInternal.appPool.hold "$1"}}"
    (builtins.readFile ./deploy-report.sh)
    (builtins.readFile ./sync/read.sh)
    (builtins.readFile ./sync/mcp.sh)
    (builtins.readFile ./sync/install.sh)
    (builtins.readFile ./sync/forget.sh)
  ];
}
