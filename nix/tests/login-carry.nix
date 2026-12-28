# nixos-test-vms config for modules/login-carry.nix: second factors through
# the update that moved LosOS Login's store from its own SQLite file to
# rqlite.
#
# On both boxes people add authenticator apps, and then their rows are put
# where the older build kept them, with rqlite gone. `box` starts this tree on
# that: a password alone must never open it. `late` first starts without the
# carry-over, where the apps are gone and a password is enough, and one person
# adds a new app; the next update must bring the other person's app back and
# leave the new one alone. Last, its old file changes again. The steps are nix/tests/login-carry.py.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  # The admin pages themselves are not under test; one file stands in.
  stubUi = pkgs.runCommand "stub-admin-ui" { } ''
    mkdir -p $out
    echo "admin ui" > $out/index.html
  '';
  node =
    { lib, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
      ];
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        admin.ui = stubUi;
        git.enable = false;
      };
      specialisation.without-carry.configuration = {
        systemd.services.losos-login-carry.enable = false;
      };
      systemd.services.lososd.path = lib.mkForce [ pkgs.coreutils ];
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
        pkgs.sqlite
      ];
      virtualisation = {
        memorySize = 1536;
        cores = 2;
      };
    };
in
pkgs.testers.nixosTest {
  name = "losos-login-carry";
  nodes = {
    box = node;
    late = node;
  };
  testScript = builtins.readFile ./login-box.py + builtins.readFile ./login-carry.py;
}
