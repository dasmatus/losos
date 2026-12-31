# nixos-test-vms config for what runs on the box, as its owner sees it: the
# state of each app and each service of the Store, its page, its pin.
#
# A box, a machine that stands in for the Store's sources, and a laptop with
# a browser. The box already has the image of one service and of one app;
# the image of a second service can be found in the list and fetched from
# nowhere. Installed through the API, as the Store does it:
#
#   1. the service with an image runs, has a port of its own, and its page
#      answers on that port from the laptop;
#   2. the other one is called failed, with the reason, and has no page;
#   3. the app stands in the same list; stopping it is seen;
#   4. in the browser the page of the Store shows all three, the pin puts the
#      service in the sidebar, and the pages without a script do the same;
#   5. an administrator mends the broken service in the browser: its page
#      says why it does not work, the editor what the box would refuse, and
#      the corrected Compose file runs; the Store's version comes back;
#   6. a service taken off leaves the list.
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
  plans = import ./deployed/plans.nix { inherit pkgs after; };

  site = pkgs.writeTextDir "site/index.html" ''
    <!doctype html><title>Films</title><h1>Films on this box</h1>
  '';
  # Listens where the service of this name does, and holds one page.
  image =
    name: port:
    pkgs.dockerTools.buildImage {
      inherit name;
      tag = "latest";
      copyToRoot = [
        pkgs.busybox
        site
      ];
      config.Cmd = [ "/bin/httpd" "-f" "-p" (toString port) "-h" "/site" ];
    };
  films = image "jellyfin/jellyfin" 8096;
  notes = image "losos-notes" 8091;
  graphs = image "losos-graphs" 3333;
in
pkgs.testers.nixosTest {
  name = if after then "losos-deployed" else "losos-deployed-before";
  globalTimeout = 2 * 3600;

  nodes = {
    box = { nodes, ... }: {
      imports =
        map (name: tree + "/modules/${name}.nix") [
          "options"
          "containers"
          "tls"
          "daemon"
          "identity"
          "quadlets"
        ]
        ++ [
          (tree + "/modules/apps")
          ./patient.nix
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
        docker.enable = true;
        store.enable = true;
      };
      # What modules/configuration.nix gives the real box.
      users.groups.notshared.gid = 1000;
      users.users.notshared = {
        uid = 1000;
        isNormalUser = true;
        group = "notshared";
        homeMode = "700";
      };
      systemd.tmpfiles.rules = [ "d /home/notshared/data 0700 notshared notshared -" ];
      environment.etc."losos-test/films.tar.gz".source = films;
      environment.etc."losos-test/notes.tar.gz".source = notes;
      environment.etc."losos-test/graphs.tar.gz".source = graphs;
      virtualisation = {
        memorySize = 3072;
        cores = 2;
        diskSize = 4096;
        vlans = [ 1 ];
      };
    };

    internet = internet.machine;

    laptop = _: {
      imports = [
        screens.browser
        ./patient.nix
      ];
      environment.systemPackages = [ pkgs.curl ];
      environment.etc = lib.mapAttrs' (
        name: file: lib.nameValuePair "losos-test/plan-${name}.json" { source = file; }
      ) plans;
      virtualisation.vlans = [ 1 ];
    };
  };

  testScript =
    "AFTER = ${if after then "True" else "False"}\n"
    + builtins.readFile ./patient-boot.py
    + builtins.readFile ./deployed/box.py
    + builtins.readFile ./deployed/script.py;
}
