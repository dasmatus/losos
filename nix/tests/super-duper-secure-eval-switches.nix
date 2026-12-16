# Evaluation checks of Super duper secure messaging mode with one of its
# switches off: without Tor nothing routes through it, and without the
# suggestions nothing serves or reads the model. Called from
# nix/tests/super-duper-secure-eval.nix, which checks the mode as shipped.
{
  lib,
  self,
  must,
  serviceName,
  suggestionsPath,
  apiRule,
  torSocksRule,
  torSocksPort,
}:

let
  torOff =
    (self.nixosConfigurations.install.extendModules {
      modules = [
        {
          losos.superDuperSecureMessaging.enable = true;
          losos.superDuperSecureMessaging.tor.enable = false;
        }
      ];
    }).config;

  suggestionsOff =
    (self.nixosConfigurations.install.extendModules {
      modules = [
        {
          losos.superDuperSecureMessaging.enable = true;
          losos.superDuperSecureMessaging.suggestions.enable = false;
        }
      ];
    }).config;

  torSvc = torOff.systemd.services.${serviceName} or { };
  torFlags = (torSvc.environment or { }).LOSOS_SIMPLEX_FLAGS or "";
  torAfter = torSvc.after or [ ];
  torWants = torSvc.wants or [ ];

  fwTorOff = torOff.networking.firewall.extraCommands or "";
  fwStopTorOff = torOff.networking.firewall.extraStopCommands or "";

  suggestionsOffEnv = suggestionsOff.systemd.services.lososd.environment or { };
  suggestionsOffLocations = suggestionsOff.services.nginx.virtualHosts."losos-front".locations or { };
  suggestionsOffEnvValue = suggestionsOffEnv.LOSOS_SUPER_DUPER_SECURE_SUGGESTIONS or "";
in
# tor.enable = false: no Tor anywhere.
assert must (
  !(lib.hasInfix "--socks-proxy" torFlags)
) "tor off still passes --socks-proxy: ${torFlags}";
assert must (
  !(lib.hasInfix "--socks-mode" torFlags)
) "tor off still passes --socks-mode: ${torFlags}";
assert must (
  !(lib.hasInfix "--host-mode" torFlags)
) "tor off still passes --host-mode: ${torFlags}";
assert must (
  !(lib.hasInfix "--tcp-timeout" torFlags)
) "tor off still passes --tcp-timeout: ${torFlags}";
assert must (lib.hasInfix "--smp-proxy always" torFlags)
  "tor off loses --smp-proxy always: ${torFlags}";
assert must (lib.hasInfix "--smp-proxy-fallback no" torFlags)
  "tor off loses --smp-proxy-fallback no: ${torFlags}";
assert must (!(lib.elem "tor.service" torAfter)) "tor off still orders after tor.service";
assert must (!(lib.elem "tor.service" torWants)) "tor off still wants tor.service";
assert must (!torOff.services.tor.enable) "tor off still enables services.tor";
assert must (!torOff.services.tor.client.enable) "tor off still enables services.tor.client";
assert must (
  !(lib.hasInfix "iptables -w -I ${torSocksRule}" fwTorOff)
) "tor off still inserts the Tor SOCKS rule";
assert must (
  !(lib.hasInfix "iptables -w -D ${torSocksRule}" fwTorOff)
) "tor off still deletes the Tor SOCKS rule";
assert must (
  !(lib.hasInfix "iptables -w -D ${torSocksRule}" fwStopTorOff)
) "tor off still removes the Tor SOCKS rule on stop";
assert must (
  !(lib.hasInfix "--dport ${toString torSocksPort}" fwTorOff)
) "tor off has a rule for the Tor SOCKS port";
assert must (lib.hasInfix "iptables -w -I ${apiRule}" fwTorOff) "tor off loses the API rule";
assert must (
  suggestionsOffEnvValue == "0"
) "suggestions off does not set LOSOS_SUPER_DUPER_SECURE_SUGGESTIONS=0";
assert must (
  !(suggestionsOffLocations ? ${suggestionsPath})
) "suggestions off still serves ${suggestionsPath}";
true
