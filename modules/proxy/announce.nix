# losos-registrar announce: the box registers with its edge and tells it every
# few seconds that it is there. Which edge, and when, is lososd's to say
# (modules/proxy.nix).
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.edgeGateway;
  link = config.lososInternal.edgeLink;
  registrar = cfg.registrar.package;
  lend = link.public && config.losos.inference.lend.enable && !config.losos.ai.disable;
  publicTls = import ../public-tls-lib.nix { inherit lib; };
  passthrough = link.public && cfg.tlsPassthrough.enable && config.services.nginx.enable;
  pathEnv = "/run/losos/edge-path.env";
  # A configured edge is dialled before lososd's first scan, but never by a
  # box that only links to the gateway it is connected to.
  waits = cfg.registrarUrl == null || link.joined;

  # announce flags. --token-file is a path (read at runtime), not the secret,
  # so it's safe to put on the command line / in the store. The registrar URL
  # is systemd's own `${VAR}` expansion of the path lososd wrote, with the
  # configured edge as the unit's Environment= default (EnvironmentFile=
  # overrides Environment=, in that order, by systemd.exec(5)).
  announceArgs = lib.concatStringsSep " " (
    [
      "announce"
      "--registrar-url"
      "\${LOSOS_EDGE_PATH_URL}"
      "--appliance-id"
      (lib.escapeShellArg cfg.applianceId)
      "--hostname"
      (lib.escapeShellArg cfg.hostname)
      "--token-file"
      (lib.escapeShellArg cfg.tokenFile)
      "--heartbeat-interval"
      (lib.escapeShellArg cfg.heartbeatInterval)
      # The mesh's idle signal rides on the announce loop, the box's only
      # regular call to the edge. With the mesh off nothing reads it.
      "--idle-load-threshold"
      (lib.escapeShellArg (toString config.losos.cluster.idleLoadThreshold))
      # The relay pass lososd got from the official edge (record_view), for a
      # local edge to forward. Read on every heartbeat; no file sends none.
      "--relay-pass-file"
      "/run/losos/relay-pass"
      # lososd's marker that the owner let this edge manage the box
      # (publish_managed), read on every heartbeat, and the edge's answers.
      "--managed-file"
      "/run/losos/edge-managed"
      "--answer-file"
      link.answerFile
      # The Tor and I2P addresses the edge made for this box, when it makes
      # any (modules/edge-hidden.nix): kept for LosOS Login and the Network
      # page (modules/hidden-lib.nix), removed when the edge makes none.
      "--hidden-file"
      (import ../hidden-lib.nix { inherit lib pkgs; }).edgeFile
      # Where announce leaves the hostname an edge refuses as another box's
      # (409). lososd draws the box a new name when its own was picked
      # (backend/src/host_name/clash.rs, LOSOS_HOST_NAME_REFUSED_FILE).
      "--refused-file"
      "/run/losos/host-name-refused"
      # This box's accounts and name, for an edge with a sign-in address
      # (edge/registrar/src/sign_in.rs), which gets the names as keyed hashes.
      "--people-file"
      "/var/lib/losos-identity/users.yml"
      "--lan-name"
      (lib.escapeShellArg config.networking.hostName)
    ]
    # The names this box holds its own certificate for, and where to keep
    # the names the edge routes here (modules/public-tls.nix).
    ++ lib.optionals passthrough [
      "--tls-ready-file"
      publicTls.readyFile
      "--tls-names-file"
      publicTls.namesFile
    ]
    # An empty list of names: the edge ends TLS for none of them here.
    ++ lib.optionals link.joined [
      "--tls-ready-file"
      "/dev/null"
    ]
  );

  # What the box lends to models split across boxes, written by
  # losos-llm-rpc while it runs (modules/inference-lend.nix). Read on every
  # heartbeat; no file lends nothing.
  lendArgs = lib.optionalString lend " --llm-lend-file /run/losos-llm/lend";
  # hivemind's key and pairings out, the edge's standbys back (edge failover).
  hiveArgs = lib.optionalString config.lososInternal.swarmSide.hivemind " --hive-file /run/losos-hivemind/edge.json --candidates-file /run/losos-hivemind/candidates";
in
{
  imports = [ ./link.nix ];

  config.systemd.services.losos-registrar-announce = lib.mkIf link.live {
    description = "losos registrar announce: register and heartbeat with the edge";
    wantedBy = [ "multi-user.target" ];
    after = [ "network-online.target" ];
    wants = [ "network-online.target" ];
    unitConfig.ConditionPathExists = [
      "!/run/losos/edge-none"
    ]
    ++ lib.optional waits pathEnv;
    environment = lib.optionalAttrs (cfg.registrarUrl != null) {
      LOSOS_EDGE_PATH_URL = cfg.registrarUrl;
    };
    # No hard dependency on the tunnel: announce retries forever.
    serviceConfig = {
      EnvironmentFile = "-${pathEnv}";
      ExecStart = "${registrar}/bin/losos-registrar ${announceArgs}${lendArgs}${hiveArgs}";
      Restart = "always";
      RestartSec = 5;
      PrivateTmp = true;
      NoNewPrivileges = true;
    };
  };
}
