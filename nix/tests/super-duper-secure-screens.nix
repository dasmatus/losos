# The pull request's pictures of the mode, from the real admin UI on a
# booted box: the chat list with the mode off (before) and on, the new chat
# dialog's three tabs, and a contact and a group conversation (after).
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  relay = import ./super-duper-secure/relay.nix {
    inherit pkgs;
    inherit (pkgs) lib;
  };
  screens = import ./screens { inherit pkgs; };
  box = import ./super-duper-secure/box.nix {
    inherit pkgs lososPkgs relay;
    ui = import ./ui-without-lab.nix { inherit pkgs lososPkgs; };
  };
in
pkgs.testers.nixosTest {
  name = "losos-super-duper-secure-screens";
  globalTimeout = 2 * 3600;

  nodes = {
    # The relay also carries the browser's traffic: the browser runs in the
    # driver, as in chat.nix, since a third VM is too slow under TCG.
    relay = {
      imports = [ relay.node ];
      networking.extraHosts = "192.168.1.1 mattbox.local";
      systemd.services.socks = {
        wantedBy = [ "multi-user.target" ];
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
    };
    box =
      { lib, ... }:
      {
        imports = [ box ];
        # The same box before the mode: chat as main ships it.
        specialisation.modeOff.configuration.losos.superDuperSecureMessaging.enable = lib.mkForce false;
      };
  };

  testScript = ''
    CAPTURE = "${screens.capture}/bin/losos-capture"
  ''
  + builtins.readFile ./super-duper-secure/script.py
  + builtins.readFile ./super-duper-secure/shots.py;
}
