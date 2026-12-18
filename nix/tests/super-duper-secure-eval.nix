# Evaluation checks of the mode (no VM), so `nix flake check --no-build` goes
# red when the merged configuration drifts. The start script is opaque at
# eval time, so the module exposes its flags as LOSOS_SIMPLEX_FLAGS.
{
  pkgs,
  lib,
  self,
}:

let
  must = cond: msg: if cond then true else throw "nix/tests/super-duper-secure-eval.nix: ${msg}";

  serviceName = "losos-super-duper-secure-messaging";
  userName = "losos-super-duper-secure";
  suggestionsPath = "/sensitive/";

  stock = self.nixosConfigurations.install.config;

  on =
    (self.nixosConfigurations.install.extendModules {
      modules = [
        { losos.superDuperSecureMessaging.enable = true; }
      ];
    }).config;

  ssvc = on.systemd.services.${serviceName} or { };
  dbKey = on.losos.credentials.entries.simplex-db-key;
  scfg = ssvc.serviceConfig or { };
  senv = ssvc.environment or { };
  safter = ssvc.after or [ ];
  swants = ssvc.wants or [ ];

  flags = senv.LOSOS_SIMPLEX_FLAGS or "";

  fwOn = on.networking.firewall.extraCommands or "";
  fwStopOn = on.networking.firewall.extraStopCommands or "";

  port = on.losos.superDuperSecureMessaging.port;
  torSocksPort = on.losos.superDuperSecureMessaging.tor.socksPort;
  socks = on.services.tor.client.socksListenAddress;

  frontLocations = on.services.nginx.virtualHosts."losos-front".locations or { };
  sensitiveLocation = frontLocations.${suggestionsPath} or { };

  lososdEnv = on.systemd.services.lososd.environment or { };
  stockServices = stock.systemd.services;
  stockLososdEnv = stockServices.lososd.environment or { };

  apiRule = lib.concatStringsSep " " [
    "OUTPUT -o lo -p tcp -d 127.0.0.1 --dport ${toString port}"
    "-m owner ! --uid-owner 0"
    "-m owner ! --uid-owner ${userName}"
    "-j REJECT --reject-with tcp-reset"
  ];
  torSocksRule = lib.concatStringsSep " " [
    "OUTPUT -o lo -p tcp -d 127.0.0.1 --dport ${toString torSocksPort}"
    "-m owner ! --uid-owner ${userName}"
    "-j REJECT --reject-with tcp-reset"
  ];

  suggestionsEnv = lososdEnv.LOSOS_SUPER_DUPER_SECURE_SUGGESTIONS or "";
  stockSuggestionsEnv = stockLososdEnv.LOSOS_SUPER_DUPER_SECURE_SUGGESTIONS or "0";
  sensitiveAlias = sensitiveLocation.alias or "";
  sensitiveExtraConfig = sensitiveLocation.extraConfig or "";

  lanOnly = import ../../modules/lan-only.nix;

  # The mode with Tor or the suggestions switched off.
  switchesHold = import ./super-duper-secure-eval-switches.nix {
    inherit
      lib
      self
      must
      serviceName
      suggestionsPath
      apiRule
      torSocksRule
      torSocksPort
      ;
  };
in
# The stock install runs it: on by default wherever chat is (Matus, 12-17).
assert must (
  stockServices ? ${serviceName}
) "the stock install does not run Super duper secure messaging mode";
assert must (
  stock.losos.credentials.entries ? simplex-db-key
) "the stock install keeps no SimpleX key";
assert must (stockSuggestionsEnv == "1") "stock LOSOS_SUPER_DUPER_SECURE_SUGGESTIONS is not \"1\"";
assert must (
  stock.losos.superDuperSecureMessaging.enable
) "stock install has Super duper secure messaging mode off";
# enable = true: the service exists, statically, as its own user.
assert must (
  on.systemd.services ? ${serviceName}
) "Super duper secure messaging mode has no service";
# The database key is a sealed credential, made once, never rotated.
assert must (dbKey.services == [ serviceName ]) "simplex-db-key goes to ${toString dbKey.services}";
assert must (
  dbKey.format == "hex-32" && !dbKey.rotate
) "simplex-db-key is not a fixed hex-32 credential";
assert must (lib.elem "simplex-db-key" (
  scfg.LoadCredentialEncrypted or [ ]
)) "the key is not loaded encrypted";
assert must (!(scfg ? LoadCredential)) "the key is still loaded from a plaintext file";
assert must (!(scfg.DynamicUser or false)) "${serviceName} is DynamicUser";
assert must (
  (scfg.User or "") == userName
) "${serviceName} runs as ${scfg.User or "(nobody)"}, not ${userName}";
assert must (
  (scfg.Group or "") == userName
) "${serviceName} runs as group ${scfg.Group or "(nobody)"}, not ${userName}";
assert must (on.users.users ? ${userName}) "no static system user ${userName}";
assert must (on.users.users.${userName}.isSystemUser or false) "${userName} is not a system user";
assert must (
  (on.users.users.${userName}.group or "") == userName
) "${userName}'s group is not ${userName}";
assert must (on.users.groups ? ${userName}) "no group ${userName}";
assert must (!(on.users.users.${userName}.createHome or false)) "${userName} would get a home";
# What simplex-chat is called with.
assert must (lib.hasInfix "--smp-proxy always" flags)
  "no --smp-proxy always in LOSOS_SIMPLEX_FLAGS: ${flags}";
assert must (lib.hasInfix "--smp-proxy-fallback no" flags)
  "no --smp-proxy-fallback no in LOSOS_SIMPLEX_FLAGS: ${flags}";
assert must (lib.hasInfix "--smp-proxy always" flags) "no --smp-proxy always with Tor on: ${flags}";
assert must (torSocksPort == 9065) "tor.socksPort default is ${toString torSocksPort}, not 9065";
assert must (lib.hasInfix "--socks-proxy 127.0.0.1:${toString torSocksPort}" flags)
  "no --socks-proxy 127.0.0.1:${toString torSocksPort} in LOSOS_SIMPLEX_FLAGS: ${flags}";
assert must (lib.hasInfix "--socks-proxy 127.0.0.1:9065" flags)
  "no --socks-proxy 127.0.0.1:9065 in LOSOS_SIMPLEX_FLAGS: ${flags}";
assert must (lib.hasInfix "--socks-mode always" flags)
  "no --socks-mode always in LOSOS_SIMPLEX_FLAGS: ${flags}";
assert must (lib.hasInfix "--host-mode onion" flags)
  "no --host-mode onion in LOSOS_SIMPLEX_FLAGS: ${flags}";
assert must (lib.hasInfix "--tcp-timeout 30" flags)
  "no --tcp-timeout 30 in LOSOS_SIMPLEX_FLAGS: ${flags}";
assert must (lib.elem "tor.service" safter) "service is not after tor.service";
assert must (lib.elem "tor.service" swants) "service does not want tor.service";
# Tor, on by default.
assert must on.services.tor.enable "services.tor.enable is off";
assert must on.services.tor.client.enable "services.tor.client.enable is off";
assert must (
  (socks.addr or "") == "127.0.0.1"
) "Tor SOCKS listens on ${socks.addr or "(nothing)"}, not 127.0.0.1";
assert must (
  (socks.port or 0) == torSocksPort
) "Tor SOCKS port is ${toString (socks.port or 0)}, not tor.socksPort (${toString torSocksPort})";
assert must (socks.IsolateDestAddr or false) "Tor SOCKS has no IsolateDestAddr";
# Firewall owner rules, in the style of loopbackRule in modules/chat.nix.
assert must (lib.hasInfix "iptables -w -I ${apiRule}" fwOn)
  "no iptables -w -I for the API rule: ${fwOn}";
assert must (lib.hasInfix "iptables -w -D ${apiRule}" fwOn) "no iptables -w -D for the API rule";
assert must (lib.hasInfix "iptables -w -D ${apiRule}" fwStopOn)
  "no iptables -w -D for the API rule in extraStopCommands";
assert must (lib.hasInfix "iptables -w -I ${torSocksRule}" fwOn)
  "no iptables -w -I for the Tor SOCKS rule";
assert must (lib.hasInfix "iptables -w -D ${torSocksRule}" fwOn)
  "no iptables -w -D for the Tor SOCKS rule";
assert must (lib.hasInfix "iptables -w -D ${torSocksRule}" fwStopOn)
  "no iptables -w -D for the Tor SOCKS rule in extraStopCommands";
# Sensitive-topic suggestions (nix/sensitive-model.nix, /sensitive/ LAN only).
assert must (
  frontLocations ? ${suggestionsPath}
) "no nginx ${suggestionsPath} location with suggestions on";
assert must (lib.hasSuffix "/" sensitiveAlias) "sensitive location alias does not end in /";
assert must (lib.hasSuffix "losos-sensitive-model/" sensitiveAlias)
  "sensitive location alias is ${
    if sensitiveAlias == "" then "(none)" else sensitiveAlias
  }, not the losos-sensitive-model linkFarm";
assert must (sensitiveExtraConfig == lanOnly) "sensitive location is not LAN-only like /voice/";
assert must (suggestionsEnv == "1") "LOSOS_SUPER_DUPER_SECURE_SUGGESTIONS is not \"1\"";
assert must on.losos.superDuperSecureMessaging.suggestions.enable
  "suggestions.enable default is off";
assert must on.losos.superDuperSecureMessaging.tor.enable "tor.enable default is off";
assert must on.losos.superDuperSecureMessaging.enable "enable did not take";
assert switchesHold;

pkgs.runCommand "losos-super-duper-secure-eval" { } ''
  echo "Super duper secure messaging mode checks hold" > $out
''
