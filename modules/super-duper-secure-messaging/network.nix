# The mode's network side: relays reached through the box's own Tor (on
# unless turned off), owner rules so only this service reaches Tor's SOCKS
# port and only root and the service open the API port, and the
# sensitive-topic model served at /sensitive/, LAN only, run in the browser.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  cfg = config.losos.superDuperSecureMessaging;
  live = config.losos.chat.enable && cfg.enable;
  lanOnly = import ../lan-only.nix;
  sensitiveModel = import ../../nix/sensitive-model.nix { inherit pkgs; };

  rule =
    port: owners:
    lib.concatStringsSep " " (
      [ "OUTPUT -o lo -p tcp -d 127.0.0.1 --dport ${toString port}" ]
      ++ map (o: "-m owner ! --uid-owner ${o}") owners
      ++ [ "-j REJECT --reject-with tcp-reset" ]
    );
  rules = [
    (rule cfg.port [
      "0"
      "losos-super-duper-secure"
    ])
  ]
  ++ lib.optional cfg.tor.enable (rule cfg.tor.socksPort [ "losos-super-duper-secure" ]);
  # The API has no sign-in: whatever address simplex-chat binds, nothing
  # reaches the port except over 127.0.0.1, from the box or the LAN.
  inbound = "INPUT -p tcp ! -d 127.0.0.1 --dport ${toString cfg.port} -j REJECT --reject-with tcp-reset";
  inbound6 = "INPUT -p tcp --dport ${toString cfg.port} -j REJECT --reject-with tcp-reset";
in
{
  config = lib.mkMerge [
    (lib.mkIf (live && config.networking.firewall.enable) {
      networking.firewall.extraCommands =
        lib.concatMapStrings (r: ''
          iptables -w -D ${r} 2>/dev/null || true
          iptables -w -I ${r}
        '') (rules ++ [ inbound ])
        + ''
          ip6tables -w -D ${inbound6} 2>/dev/null || true
          ip6tables -w -I ${inbound6} 2>/dev/null || true
        '';
      networking.firewall.extraStopCommands =
        lib.concatMapStrings (r: ''
          iptables -w -D ${r} 2>/dev/null || true
        '') (rules ++ [ inbound ])
        + ''
          ip6tables -w -D ${inbound6} 2>/dev/null || true
        '';
    })

    (lib.mkIf (live && cfg.tor.enable) {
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

    (lib.mkIf (live && cfg.suggestions.enable) {
      services.nginx.virtualHosts."losos-front".locations."/sensitive/" = {
        alias = "${sensitiveModel}/";
        extraConfig = lanOnly;
      };
    })
  ];
}
