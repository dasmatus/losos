# rqlite: the Raft-replicated SQLite store behind LosOS Login's sessions,
# second factors and OAuth grants (modules/login.nix), so they scale across
# Docker Swarm nodes. Imported by modules/login.nix.
#
# Nothing talks to it without a secret, on loopback either. A program needs
# the password (`rqlite-password`) and checks the node's certificate, on the
# HTTP port, which never leaves loopback: a node that does not lead passes a
# request on to the one that does. Another node needs a certificate this one
# was told about (peerCertificates) and, to join, the password. A listed box
# is trusted with everything in here: the certificate alone lets it replicate.
# login-rqlite.sh stops the start without the box's two credentials.
#
# The boxes of a cluster share one password: a node checks it again on what
# another passes on. Each keeps its own key, so taking a box out is taking its
# certificate off the list.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.identity;
  # A box that had rqlite off never checked its cluster settings. They stay
  # unused as long as the retired `false` is in its overrides.nix.
  rqlite =
    cfg.rqlite
    // lib.optionalAttrs (cfg.rqlite.enable == false) {
      advertiseAddr = null;
      join = [ ];
      peerCertificates = [ ];
    };
  enabled = cfg.enable && config.losos.admin.enable && config.losos.admin.ui != null;
  peopleFile = "/var/lib/losos-identity/users.yml";
  # Being in the mesh is not enough: only advertiseAddr leaves loopback.
  cluster = rqlite.advertiseAddr != null;
  address = if cluster then rqlite.advertiseAddr else "127.0.0.1";
  dataDir = "/var/lib/losos-login-rqlite";
  runtimeDir = "/run/losos-login-rqlite";
  client = import ./login-rqlite-client.nix {
    inherit rqlite;
    credentials = "%d";
  };
  secrets = pkgs.writeShellApplication {
    name = "losos-login-rqlite-secrets";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.openssl
    ];
    text = builtins.readFile ./login-rqlite.sh + builtins.readFile ./login-rqlite-member.sh;
  };
  # The password goes in on stdin, off the command line.
  ready = pkgs.writeShellScript "losos-login-rqlite-ready" ''
    password=$(<"$CREDENTIALS_DIRECTORY/rqlite-password")
    for _ in $(${pkgs.coreutils}/bin/seq 1 30); do
      if printf 'user = "losos:%s"\n' "$password" \
        | ${pkgs.curl}/bin/curl -fsS --max-time 5 --config - \
          --cacert ${client.certificate} ${client.url}/readyz >/dev/null; then
        ${pkgs.coreutils}/bin/rm -f "$STATE_DIRECTORY/joining"
        exit 0
      fi
      ${pkgs.coreutils}/bin/sleep 1
    done
    exit 1
  '';
in
{
  config = lib.mkIf enabled {
    assertions = [
      {
        assertion = rqlite.join == [ ] || cluster;
        message = "losos.identity.rqlite.join needs losos.identity.rqlite.advertiseAddr: peers must reach this node.";
      }
      {
        assertion = !cluster || rqlite.peerCertificates != [ ];
        message = "losos.identity.rqlite.advertiseAddr needs losos.identity.rqlite.peerCertificates: the node port opens only to boxes whose certificate is listed.";
      }
      {
        assertion = lib.all (c: builtins.match "[A-Za-z0-9+/]+=*" c != null) rqlite.peerCertificates;
        message = "losos.identity.rqlite.peerCertificates: each entry is the base64 of one certificate, without its BEGIN and END lines.";
      }
    ];

    systemd.services.losos-login-rqlite = {
      description = "rqlite Raft-replicated SQLite store for LosOS Login";
      after = [ "network.target" ];
      # Restarted in one step. Stopped first, losos-login.path would start it
      # again from the old unit, and an update would leave that one running.
      stopIfChanged = false;
      # Not before the claim: there is nobody to sign in yet.
      unitConfig.ConditionPathExists = peopleFile;
      environment = {
        CERTIFICATE_CONFIG = "${./login-rqlite.cnf}";
        ADDRESS = "${address}:${toString rqlite.raftPort}";
        JOIN = lib.concatStringsSep "," rqlite.join;
        NODE_ID = rqlite.nodeId;
        PEER_CERTIFICATES = lib.concatStringsSep " " rqlite.peerCertificates;
      };
      serviceConfig = {
        User = "losos-login";
        Group = "losos-login";
        StateDirectory = "losos-login-rqlite";
        StateDirectoryMode = "0700";
        # For the certificate; the files with secrets in them are 0600.
        RuntimeDirectory = "losos-login-rqlite";
        RuntimeDirectoryMode = "0755";
        ExecStartPre = "${secrets}/bin/losos-login-rqlite-secrets";
        # NODE_ID as the database knows it, and NODE_FLAGS for its address.
        EnvironmentFile = "-${runtimeDir}/node.env";
        ExecStart = lib.concatStringsSep " " [
          "${pkgs.rqlite}/bin/rqlited"
          "-node-id \${NODE_ID}"
          "-http-addr 127.0.0.1:${toString rqlite.httpPort}"
          "-auth ${runtimeDir}/auth.json"
          "-http-cert ${runtimeDir}/cert.pem"
          "-http-key ${runtimeDir}/key.pem"
          "-node-cert ${runtimeDir}/cert.pem"
          "-node-key ${runtimeDir}/key.pem"
          "-node-ca-cert ${runtimeDir}/trusted.pem"
          "-node-verify-client"
          "-node-verify-server-name losos-rqlite"
          "$NODE_FLAGS"
          dataDir
        ];
        ExecStartPost = ready;
        TimeoutStartSec = "4min"; # longer than `ready` ever tries
        Restart = "always";
        RestartSec = "2s";
        NoNewPrivileges = true;
        PrivateTmp = true;
        PrivateDevices = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        ProtectProc = "invisible";
        ProtectKernelTunables = true;
        ProtectKernelModules = true;
        ProtectControlGroups = true;
        RestrictAddressFamilies = [
          "AF_INET"
          "AF_INET6"
          "AF_UNIX"
        ];
        RestrictNamespaces = true;
        LockPersonality = true;
        SystemCallArchitectures = "native";
        CapabilityBoundingSet = "";
        UMask = "0077";
      };
    };

    systemd.services.lososd.environment = {
      LOSOS_LOGIN_RQLITE_URL = client.url;
      LOSOS_LOGIN_RQLITE_PASSWORD_FILE = client.passwordFile;
      LOSOS_LOGIN_RQLITE_CERT = client.certificate;
    };

    # The node port alone. Certificates guard it, and the HTTP port stays shut.
    networking.firewall.allowedTCPPorts = lib.mkIf cluster [ rqlite.raftPort ];
  };
}
