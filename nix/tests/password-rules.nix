# nixos-test-vms config for the box's own password rules (Settings > Users >
# Password rules, backend/src/password_rules.rs).
#
# The box runs LosOS Login, lososd and nginx as they ship. An administrator
# saves rules with an example password that keeps them, and then
#
#   * rules saved before they were a script still hold;
#   * rules no example keeps, scripts with a mistake or without an end, and
#     anyone who is not an administrator are refused;
#   * every way of setting a password is held to the rules, and the
#     password that comes out of it signs in;
#   * a password set before the rules goes on working, and the rules are
#     still there after lososd restarts;
#   * a browser on the LAN shows them to the administrator and to whoever
#     chooses a password, on a desktop and a phone, with nothing refused by
#     the page's policy.
#
# With `before` (the admin pages and lososd from before a change, built by
# the caller) the specialisation `before` runs them on the same box, for the
# pull request's "before" pictures; the flake's check leaves it out.
{
  pkgs,
  before ? null,
}:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  noLab = import ./admin-ui-without-lab.nix;
  screens = import ./screens { inherit pkgs; };
  # The same browser with an emoji font: some rules ask for one.
  emoji = import ./fonts.nix {
    inherit pkgs;
    extra = [ pkgs.noto-fonts-color-emoji ];
  };
  withEmoji = builtins.replaceStrings [ "${import ./fonts.nix { inherit pkgs; }}" ] [ "${emoji}" ];
  capture = pkgs.writeShellScriptBin "losos-capture" (withEmoji screens.capture.text);
in
pkgs.testers.nixosTest {
  name = "losos-password-rules";
  globalTimeout = 2 * 3600;

  nodes = {
    box = {
      imports = [
        (import ./profile-box.nix {
          inherit pkgs;
          adminUi = noLab lososPkgs.losos-admin-ui;
          lososCtl = lososPkgs.losos-ctl;
        })
      ];
      specialisation = lib.optionalAttrs (before != null) {
        before.configuration.losos = {
          admin.ui = lib.mkOverride 40 (noLab before.losos-admin-ui);
          backend.package = lib.mkOverride 40 before.losos-ctl;
        };
      };
    };

    # A computer on the LAN. The browser runs in the test driver and reaches
    # the box through this machine's SOCKS proxy, as in nix/tests/home.nix.
    laptop =
      { nodes, ... }:
      {
        networking.extraHosts = "${nodes.box.networking.primaryIPAddress} mattbox.local";
        systemd.services.socks = {
          wantedBy = [ "multi-user.target" ];
          after = [ "network-online.target" ];
          wants = [ "network-online.target" ];
          serviceConfig = {
            ExecStart = "${pkgs.microsocks}/bin/microsocks -i 0.0.0.0 -p 1080";
            DynamicUser = true;
          };
        };
        networking.firewall.allowedTCPPorts = [ 1080 ];
        virtualisation.forwardPorts = [
          {
            from = "host";
            host.port = 1080;
            guest.port = 1080;
          }
        ];
        environment.systemPackages = [
          pkgs.curl
          pkgs.jq
        ];
        virtualisation.vlans = [ 1 ];
      };
  };

  testScript = ''
    BEFORE = ${if before == null then "False" else "True"}
    CAPTURE = "${capture}/bin/losos-capture"
  ''
  + withEmoji screens.handbookScript
  + builtins.readFile ./password-rules/pictures.py
  + builtins.readFile ./password-rules/box.py
  + builtins.readFile ./password-rules/rules.py
  + builtins.readFile ./password-rules/pages.py;
}
