# nixos-test-vms config for the second step of the sign-in without
# JavaScript (backend/plugins/basic/src/signin.rs).
#
# LosOS Login tells the page which second steps a person has, and the page
# picks its next form by the answer: with JavaScript off a browser can type
# an authenticator app's code and cannot use a passkey. Matus and Eva have
# an app each; both must be shown the code form, and the code must let them
# in. The output holds the pictures the pull request shows. The steps are
# nix/tests/no-js-code.py.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
in
pkgs.testers.nixosTest {
  name = "losos-no-js-code";
  nodes = {
    box = {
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
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = import ./admin-ui-without-lab.nix lososPkgs.losos-admin-ui;
        git.enable = false;
      };
      environment.systemPackages = [ pkgs.jq ];
      virtualisation = {
        memorySize = 1536;
        cores = 2;
      };
    };
    laptop = {
      imports = [ screens.browser ];
      environment.systemPackages = [ pkgs.curl ];
    };
  };
  testScript = builtins.readFile ./login-box.py + builtins.readFile ./no-js-code.py;
}
