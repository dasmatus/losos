# Super duper secure messaging mode: an opt-in second messaging mode in
# LosOS Chat, sitting ALONGSIDE the Matrix rooms; nothing about ordinary
# chat changes. Conversations are SimpleX contacts in a separate SimpleX
# database; messages are end-to-end encrypted (double ratchet with post-
# quantum KEM); relay (SMP) servers cannot read them; private message
# routing is always on ("--smp-proxy always", "--smp-proxy-fallback no"),
# so the recipient's server never learns which server the box talks to.
# No user identifiers at all: no phone number, no username, no ID; contacts
# are added only by one-time invitation links passed out of band. Message
# content is never logged (simplex-chat -l error); lososd never logs it.
# Nothing touches Synapse or Matrix; nothing leaves the box except
# encrypted to SimpleX relays.
#
# TOR BY DEFAULT (losos.superDuperSecureMessaging.tor.enable, on unless
# turned off): with it, every connection to SimpleX relays goes through
# this box's Tor client, preferring the relays' .onion addresses, so no
# relay sees this box's IP address; simplex-chat gets
#   --socks-proxy 127.0.0.1:<tor.socksPort> --socks-mode always --host-mode onion
#   --tcp-timeout 30
# (not --required-host-mode, so custom relays without onion addresses
# still work). With tor.enable = false no Tor flags are passed, no Tor
# client is started, and SimpleX relays see this box's IP address. With
# tor.enable the service runs after and wants tor.service.
#
# Normally modules/hidden-lib.nix keeps Tor's SOCKS port off because
# anything on the box (a hostNetwork pod included) could otherwise use it.
# Here Tor runs its SOCKS listener only because this service needs it, so
# an iptables owner rule, in the style of loopbackRule in modules/chat.nix,
# lets only the losos-super-duper-secure user open
# 127.0.0.1:<tor.socksPort>; everyone else gets REJECT tcp-reset. A second
# owner rule protects simplex-chat's WebSocket API port: only root (uid 0,
# lososd) and the losos-super-duper-secure user may open
# 127.0.0.1:<port>; loopback alone would keep the LAN out, not this box,
# where a hostNetwork pod or any other account could speak to it.
#
# A STATIC system user and group `losos-super-duper-secure`, not
# DynamicUser, because the owner rules above need a known user to match
# on; no home, no shell.
#
# The backend is the SimpleX Chat CLI (simplex-chat 7.1.7,
# nix/simplex-chat.nix) run as a hardened service. It keeps one SimpleX
# user profile per LosOS person in ONE encrypted (SQLCipher) database
# under /var/lib/losos-super-duper-secure-messaging/simplex. The random
# database key is made ONCE (32 random bytes, base64, umask 077, root
# 0400) at /var/secrets/losos-super-duper-secure-messaging/db.key by the
# losos-super-duper-secure-messaging-setup oneshot, which never overwrites
# it; it reaches the service as the systemd credential `db.key`; it is
# never echoed, logged, or placed in the Nix store. /var is persisted by
# modules/impermanence.nix, so state survives reboots.
#
# simplex-chat serves its WebSocket API on 127.0.0.1:<port> only (verified;
# -p binds 127.0.0.1); no firewall port is opened. lososd is its one
# client (backend/src/super_duper_secure.rs): it needs
# LOSOS_SUPER_DUPER_SECURE_API = 127.0.0.1:<port> and keeps the person ->
# SimpleX userId map at LOSOS_SUPER_DUPER_SECURE_USERS_FILE. It runs after
# and wants this service. Options: losos.superDuperSecureMessaging.*,
# effective only when losos.chat.enable too. smpServers (empty = SimpleX's
# preset servers).
#
# Sensitive-topic suggestions (losos.superDuperSecureMessaging.suggestions.enable,
# on by default; suggest only, never switch by itself): nix/sensitive-model.nix
# (multilingual-e5-small int8 ONNX + tokenizer, MIT; runs in the person's
# browser on ONNX Runtime's WebAssembly backend; nothing is downloaded on
# a box) is served by nginx at /sensitive/ (LAN only, like /voice/ in
# modules/calls.nix) and lososd is told LOSOS_SUPER_DUPER_SECURE_SUGGESTIONS=1
# (else 0). The check runs in the person's browser, never on the box.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.superDuperSecureMessaging;

  package = pkgs.callPackage ../nix/simplex-chat.nix { };

  secretsDir = "/var/secrets/losos-super-duper-secure-messaging";
  keyFile = "${secretsDir}/db.key";

  lanOnly = import ./lan-only.nix;
  sensitiveModel = import ../nix/sensitive-model.nix { inherit pkgs; };

  live = config.losos.chat.enable && cfg.enable;
  suggestionsOn = cfg.enable && cfg.suggestions.enable;

  # Every argument simplex-chat gets except `-d`, `-k`, which are added
  # at exec time; no key material in here. `-s` takes the smpServers
  # joined with spaces, only when the list is non-empty; Tor flags only
  # when tor.enable.
  simplexArgs =
    [
      "-p"
      (toString cfg.port)
      "-y"
      "--user-display-name"
      "LosOS"
      "--smp-proxy"
      "always"
      "--smp-proxy-fallback"
      "no"
    ]
    ++ lib.optionals (cfg.smpServers != [ ]) [
      "-s"
      (lib.concatStringsSep " " cfg.smpServers)
    ]
    ++ lib.optionals cfg.tor.enable [
      "--socks-proxy"
      "127.0.0.1:${toString cfg.tor.socksPort}"
      "--socks-mode"
      "always"
      "--host-mode"
      "onion"
      "--tcp-timeout"
      "30"
    ]
    ++ [
      "-l"
      "error"
    ];

  # Only root (lososd) and the simplex user may open simplex-chat's
  # WebSocket API on loopback. Same shape as loopbackRule in
  # modules/chat.nix. modules/daemon.nix says why an owner match.
  apiRule = lib.concatStringsSep " " (
    [
      "OUTPUT -o lo -p tcp -d 127.0.0.1 --dport ${toString cfg.port}"
      "-m owner ! --uid-owner 0"
      "-m owner ! --uid-owner losos-super-duper-secure"
    ]
    ++ [ "-j REJECT --reject-with tcp-reset" ]
  );

  # With Tor, its SOCKS port answers on loopback; only the simplex user
  # may use it. Same shape as loopbackRule in modules/chat.nix.
  torSocksRule = lib.concatStringsSep " " (
    [
      "OUTPUT -o lo -p tcp -d 127.0.0.1 --dport ${toString cfg.tor.socksPort}"
      "-m owner ! --uid-owner losos-super-duper-secure"
    ]
    ++ [ "-j REJECT --reject-with tcp-reset" ]
  );

  # Everything interpolated from Nix is rendered shell-safe; the key is
  # read into an argument at exec time and never echoed.
  wrapper = pkgs.writeShellScript "losos-super-duper-secure-messaging" ''
    exec ${lib.escapeShellArg (lib.getExe package)} \
      -d "$STATE_DIRECTORY/simplex" \
      -k "$(cat "$CREDENTIALS_DIRECTORY/db.key")" \
      ${lib.escapeShellArgs simplexArgs}
  '';

  # The database key, made once and never overwritten.
  setup = pkgs.writeShellApplication {
    name = "losos-super-duper-secure-messaging-setup";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.openssl
    ];
    meta.mainProgram = "losos-super-duper-secure-messaging-setup";
    text = ''
      install -d -m 0700 ${lib.escapeShellArg secretsDir}
      umask 077
      if [ ! -e ${lib.escapeShellArg keyFile} ]; then
        tmp=${lib.escapeShellArg (keyFile + ".tmp")}
        openssl rand -base64 32 > "$tmp"
        chmod 0400 "$tmp"
        mv "$tmp" ${lib.escapeShellArg keyFile}
      fi
    '';
  };
in
{
  config = lib.mkMerge [
    (lib.mkIf config.losos.chat.enable {
      systemd.services.lososd.environment.LOSOS_SUPER_DUPER_SECURE_SUGGESTIONS =
        if suggestionsOn then "1" else "0";
    })

    (lib.mkIf live (
      lib.mkMerge [
        {
          users.groups.losos-super-duper-secure = { };
          users.users.losos-super-duper-secure = {
            isSystemUser = true;
            group = "losos-super-duper-secure";
          };

          systemd.services.losos-super-duper-secure-messaging-setup = {
            description = "Prepare Super duper secure messaging mode: the SimpleX database key";
            wantedBy = [ "multi-user.target" ];
            before = [ "losos-super-duper-secure-messaging.service" ];
            serviceConfig = {
              Type = "oneshot";
              RemainAfterExit = true;
              ExecStart = lib.getExe setup;
            };
          };

          systemd.services.losos-super-duper-secure-messaging = {
            description = "Super duper secure messaging mode (SimpleX Chat CLI)";
            wantedBy = [ "multi-user.target" ];
            after = [
              "network.target"
              "losos-super-duper-secure-messaging-setup.service"
            ]
            ++ lib.optional cfg.tor.enable "tor.service";
            wants = lib.optional cfg.tor.enable "tor.service";
            requires = [ "losos-super-duper-secure-messaging-setup.service" ];
            environment.LOSOS_SIMPLEX_FLAGS = lib.concatStringsSep " " simplexArgs;
            serviceConfig = {
              ExecStart = "${wrapper}";
              Type = "simple";

              User = "losos-super-duper-secure";
              Group = "losos-super-duper-secure";
              StateDirectory = "losos-super-duper-secure-messaging";
              StateDirectoryMode = "0700";
              LoadCredential = [ "db.key:${keyFile}" ];
              StandardInput = "null";

              # Hardening, as losos-chat (modules/chat.nix);
              # MemoryDenyWriteExecute is NOT safe for GHC binaries, so it
              # stays off.
              ProtectSystem = "strict";
              ProtectHome = true;
              PrivateTmp = true;
              PrivateDevices = true;
              NoNewPrivileges = true;
              CapabilityBoundingSet = "";
              ProtectKernelTunables = true;
              ProtectKernelModules = true;
              ProtectKernelLogs = true;
              ProtectControlGroups = true;
              ProtectClock = true;
              ProtectHostname = true;
              ProtectProc = "invisible"; # hides the key in argv
              ProcSubset = "pid";
              RestrictNamespaces = true;
              RestrictRealtime = true;
              RestrictSUIDSGID = true;
              LockPersonality = true;
              RestrictAddressFamilies = [
                "AF_INET"
                "AF_INET6"
                "AF_UNIX"
              ];
              SystemCallArchitectures = "native";
              SystemCallFilter = [
                "@system-service"
                "~@privileged"
              ];
              UMask = "0077";
              # It needs the internet for SimpleX relays; nothing on the
              # network needs it. IPAddressDeny: nothing special.
              Restart = "on-failure";
              MemoryMax = "512M";
            };
          };

          systemd.services.lososd = {
            after = [ "losos-super-duper-secure-messaging.service" ];
            wants = [ "losos-super-duper-secure-messaging.service" ];
            environment = {
              LOSOS_SUPER_DUPER_SECURE_API = "127.0.0.1:${toString cfg.port}";
              LOSOS_SUPER_DUPER_SECURE_USERS_FILE = "/var/lib/losos/super-duper-secure-users.json";
            };
          };

          networking.firewall = lib.mkIf config.networking.firewall.enable {
            extraCommands = ''
              iptables -w -D ${apiRule} 2>/dev/null || true
              iptables -w -I ${apiRule}
            ''
            + lib.optionalString cfg.tor.enable ''
              iptables -w -D ${torSocksRule} 2>/dev/null || true
              iptables -w -I ${torSocksRule}
            '';
            extraStopCommands = ''
              iptables -w -D ${apiRule} 2>/dev/null || true
            ''
            + lib.optionalString cfg.tor.enable ''
              iptables -w -D ${torSocksRule} 2>/dev/null || true
            '';
          };
        }

        (lib.mkIf (cfg.tor.enable) {
          services.tor = {
            enable = true;
            client.enable = true;
            client.socksListenAddress = {
              addr = "127.0.0.1";
              port = cfg.tor.socksPort;
              IsolateDestAddr = true;
            };
          };
        })
      ]
    ))

    (lib.mkIf (live && cfg.suggestions.enable) {
      services.nginx.virtualHosts."losos-front".locations."/sensitive/" = {
        alias = "${sensitiveModel}/";
        extraConfig = lanOnly;
      };
    })
  ];
}
