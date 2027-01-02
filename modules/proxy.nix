# Master proxy — appliance side.
#
# The appliance keeps its no-SSH/no-public-ports invariant: it opens zero
# inbound ports. A tunnel client (`losos-registrar tunnel-client`, QUIC)
# dials out to an edge; the edge carries public traffic back to this box's
# Nginx as streams of that one connection: the browser's own TLS, which
# this box ends with its own certificate (modules/public-tls.nix), or plain
# HTTP on :80 where the box leaves TLS to the edge. A
# losos-registrar `announce` service registers this appliance with the edge
# (POST /register) and heartbeats so the edge keeps the Traefik route alive.
#
# Which edge: lososd decides (backend/edge-core/src/drive.rs), and tells
# the two units here through /run/losos/edge-path.env — an edge found on the
# LAN first, a configured override (losos.edgeGateway.registrarUrl,
# losos.edgeGateway.tunnelEndpoint) when the owner set one and the LAN has
# none, and when neither answers it writes /run/losos/edge-none and stops
# both units, so a box with no edge in reach runs no tunnel at all. Both
# files live on /run and are gone at boot. With no override, the units wait
# for lososd's first scan rather than dial a baked-in host. With an
# override, they dial that edge until the scan, which is also what they do
# on a box that runs no lososd (nix/tests/edge-vm.nix).
#
# With losos.edgeGateway.tunnel.enable off the units run only for the gateway
# the box is connected to, and publish nothing (modules/proxy/link.nix).
#
# See handbook/docs/in-depth/master-proxy.md, the edge side in
# modules/edge.nix, and handbook/docs/in-depth/edge-federation.md for the
# path rule.
#
# Secrets: the client's file holds the box's token. It is generated at
# service start from the secret file into a 0600 runtime file
# (/run/losos-tunnel/client.json), never baked into the world-readable nix
# store.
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

  # The box ends TLS for its public names itself (modules/public-tls.nix):
  # the tunnel delivers to nginx's stream splitter instead of port 80.
  publicTls = import ./public-tls-lib.nix { inherit lib; };
  passthrough = link.public && cfg.tlsPassthrough.enable && config.services.nginx.enable;
  tunnelPort =
    if link.joined then
      link.managePort
    else if passthrough then
      publicTls.splitPort
    else
      80;
  tunnelLocal = "127.0.0.1:${toString tunnelPort}";
  # A configured edge is dialled before lososd's first scan, but never by a
  # box that only links to the gateway it is connected to.
  waits = cfg.registrarUrl == null || link.joined;

  # Runtime, 0700, root. Holds the generated client.json (with the token).
  confDir = "/run/losos-tunnel";

  # What lososd writes (backend/src/io_backend.rs). The env file names the
  # path: LOSOS_EDGE_PATH_URL (the registrar), LOSOS_EDGE_PATH_TUNNEL (the
  # tunnel endpoint) and LOSOS_EDGE_PATH_TUNNEL_PIN (where that edge's
  # certificate is pinned). The marker means "no edge in reach".
  pathEnv = "/run/losos/edge-path.env";
  noneMarker = "/run/losos/edge-none";

  # Generates client.json at start. The endpoint and the services are
  # templated in; the token is read from its 0600 file so it never lands in
  # the store.
  #
  # The pin happens here too, per edge: the edge makes its tunnel
  # certificate on its first start, and before the tunnel first dials an
  # edge the box fetches the certificate's SHA-256 from that edge's
  # registrar (the TLS-fronted URL it registers with, or the LAN URL it was
  # advertised at) and keeps it, so the tunnel accepts that certificate and
  # no other from then on: trust on first use, nothing to provision by
  # hand. A file already at the pin path (provisioned out of band) is never
  # overwritten, which is also how to pin a certificate you distributed
  # yourself. Anything that is not 64 hex characters is refused rather than
  # written, and the unit fails and retries (Restart=always).
  #
  # A box that lends memory (modules/inference-lend.nix) or hosts machines
  # (modules/docker/machines.nix) serves more services with the same token.
  # Opt-in override, or nothing: never a baked-in host. lososd's env file
  # supplies both once a scan has chosen a path. `${VAR:?}` fails the unit
  # (Restart=always) until that file is there, which is the wait for mDNS.
  pathUrlDefault =
    if cfg.registrarUrl != null then ":-${cfg.registrarUrl}" else ":?no edge discovered yet";
  pathTunnelDefault =
    if cfg.tunnelEndpoint != null then ":-${cfg.tunnelEndpoint}" else ":?no edge discovered yet";

  genClientConf = pkgs.writeShellScript "losos-tunnel-client-conf" ''
    set -eu
    remote="''${LOSOS_EDGE_PATH_TUNNEL${pathTunnelDefault}}"
    registrar="''${LOSOS_EDGE_PATH_URL${pathUrlDefault}}"
    pin_file="''${LOSOS_EDGE_PATH_TUNNEL_PIN:-${toString cfg.tunnelPinFile}}"
    if [ ! -s "$pin_file" ]; then
      pin="$(curl -fsS --max-time 20 "$registrar/tunnel-pin")"
      printf '%s' "$pin" | grep -Eq '^[0-9a-f]{64}$' || {
        echo "$registrar returned something that is not a tunnel pin" >&2
        exit 1
      }
      install -d -m 0700 "$(dirname "$pin_file")"
      printf '%s\n' "$pin" > "$pin_file.new"
      mv "$pin_file.new" "$pin_file"
      echo "pinned the tunnel of $registrar into $pin_file"
    fi
    install -d -m 0700 ${confDir}
    umask 077
    jq -n \
      --arg remote "$remote" \
      --arg pin "$(tr -d '[:space:]' < "$pin_file")" \
      --rawfile token ${cfg.tokenFile} \
      '($token | sub("\\s+$"; "")) as $token | {
        remote: $remote,
        pin: $pin,
        services: {
          ${builtins.toJSON cfg.applianceId}: { token: $token, local: ${builtins.toJSON tunnelLocal} }
    ${lib.optionalString lend ''
      , ${builtins.toJSON "${cfg.applianceId}:llm"}: { token: $token, local: "127.0.0.1:50052" }
    ''}
    ${config.lososInternal.tunnelEntries}
        }
      }' > ${confDir}/client.json.new
    mv ${confDir}/client.json.new ${confDir}/client.json
  '';
in
{
  # Wherever the tunnel goes, the box's own TLS for it goes too.
  imports = [
    ./public-tls.nix
    ./proxy/announce.nix
    ./proxy/link.nix
    ./proxy/manage.nix
  ];

  config = lib.mkIf link.live {
    # The registrar binary must exist (file contents can't be asserted at eval).
    assertions = [
      {
        assertion = registrar != null;
        message = "losos.edgeGateway.tunnel.enable needs losos.edgeGateway.registrar.package (wired by defaults.nix).";
      }
    ];

    # ── tunnel client (outbound, QUIC) ───────────────────────────────────
    systemd.services.losos-tunnel-client = {
      description = "losos tunnel client — outbound QUIC tunnel to the master-proxy edge";
      wantedBy = [ "multi-user.target" ];
      after = [ "network-online.target" ];
      wants = [ "network-online.target" ];
      # The condition is read when the unit starts: lososd stops the unit
      # when it writes the marker, and a later `systemctl restart` from the
      # daemon (the marker gone, a path written) starts it again.
      unitConfig.ConditionPathExists = [
        "!${noneMarker}"
      ]
      ++ lib.optional waits pathEnv;
      path = [
        pkgs.curl
        pkgs.coreutils
        pkgs.gnugrep
        pkgs.jq
      ];
      serviceConfig = {
        EnvironmentFile = "-${pathEnv}";
        ExecStartPre = genClientConf;
        ExecStart = "${registrar}/bin/losos-registrar tunnel-client --config ${confDir}/client.json";
        Restart = "always";
        RestartSec = 5;
        PrivateTmp = true;
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        # The pins are written under /var/secrets by ExecStartPre; the
        # configured edge's at losos.edgeGateway.tunnelPinFile, a LAN edge's
        # under losos-edge-pins/ (named by lososd).
        ReadWritePaths = [
          confDir
          "/var/secrets"
        ];
        RuntimeDirectory = "losos-tunnel";
        RuntimeDirectoryMode = "0700";
      };
    };
  };
}
