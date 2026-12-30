# nixos-test-vms config for the Store (admin-ui/app/src/store/,
# backend/src/store/). A box, a machine that stands in for Docker Hub and
# GitHub, and a laptop with a browser. One source hardly answers and one is
# large: every list still answers at once with what the box has, says that
# more is coming, and names the source that did not load at the end. Then
# the laptop photographs every page of the Store and its dialogs.
#
# `tree` is the source the box is built from; an earlier one is the "before"
# of a pull request and only takes pictures. `lososPkgs` are that tree's
# programs, handed in by the flake so that its cache has them.
{
  pkgs,
  tree ? ../..,
  after ? true,
  lososPkgs ? import (tree + "/nix/packages.nix") { inherit pkgs; },
}:

let
  inherit (pkgs) lib;
  screens = import ./screens { inherit pkgs; };
  internet = import ./store-pages/internet.nix { inherit pkgs; };
  plans = import ./store-pages/plans.nix { inherit pkgs after; };
in
pkgs.testers.nixosTest {
  name = if after then "losos-store-pages" else "losos-store-pages-before";
  globalTimeout = 3 * 3600;

  nodes = {
    box = { nodes, ... }: {
      imports = map (name: tree + "/modules/${name}.nix") [
        "options"
        "containers"
        "tls"
        "daemon"
        "identity"
      ];
      networking.hostName = "mattbox";
      networking.extraHosts = "${nodes.internet.networking.primaryIPAddress} ${toString internet.hosts}";
      security.pki.certificateFiles = [ internet.certificate ];
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = import ./admin-ui-without-lab.nix lososPkgs.losos-admin-ui;
        git.enable = false;
      };
      virtualisation = {
        memorySize = 2048;
        cores = 2;
        vlans = [ 1 ];
      };
    };

    internet = internet.machine;

    laptop = _: {
      imports = [ screens.browser ];
      environment.systemPackages = [ pkgs.curl ];
      environment.etc = lib.mapAttrs' (
        name: file: lib.nameValuePair "losos-test/plan-${name}.json" { source = file; }
      ) plans;
      virtualisation.vlans = [ 1 ];
    };
  };

  testScript = "AFTER = ${if after then "True" else "False"}\n" + builtins.readFile ./store-pages/script.py;
}
