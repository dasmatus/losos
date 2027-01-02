# nixos-test-vms config for repairs with OpenCode (modules/repair.nix,
# backend/src/repair/): the real OpenCode in its own container, a stand-in
# for its models and for three registries, and apps that do not start.
#
#   0. a Store service is repaired from its project's own Compose file on
#      GitHub; the one in the README, which wants Docker's socket, is not
#      used, and no model is asked (repair/project.py);
#   1. with the button, an app whose image is public is repaired: the first
#      model is at its limit, the next one answers, and the app runs with
#      its file's comments and its password as they were;
#   2. nothing private is in what the models were asked;
#   3. by itself, the box tries another app; its project's file does not
#      help, nor does a model, and the file is the old one again;
#   4. an app with a private image is never sent: OpenCode does not start;
#   5. the container's user reaches neither the box nor the LAN;
#   6. with the AI switch off there is no container, no button and no repair.
#
# `tree` is the source the box is built from; an earlier one is the "before"
# of a pull request and only takes pictures.
{
  pkgs,
  tree ? ../..,
  after ? true,
  # False on a tree from before repairs read the project's file.
  project ? after,
  lososPkgs ? import (tree + "/nix/packages.nix") { inherit pkgs; },
}:

let
  inherit (pkgs) lib;
  screens = import ./screens { inherit pkgs; };
  internet = import ./repair/internet.nix { inherit pkgs; };
  images = import ./repair/images.nix { inherit pkgs; };
  plans = import ./repair/plans.nix { inherit pkgs after; };
in
pkgs.testers.nixosTest {
  name = if after then "losos-repair" else "losos-repair-before";
  globalTimeout = 2 * 3600;

  nodes = {
    box = _: {
      imports =
        map (name: tree + "/modules/${name}.nix") [
          "options"
          "containers"
          "tls"
          "daemon"
          "identity"
          "quadlets"
          "config-repo"
          "ai"
        ]
        ++ [
          (tree + "/modules/apps")
          ./patient.nix
        ];
      networking.hostName = "mattbox";
      networking.extraHosts = internet.extraHosts;
      networking.interfaces.eth1.ipv4.addresses = [
        {
          address = "198.51.100.2";
          prefixLength = 24;
        }
      ];
      services.resolved.enable = true;
      # What modules/hardening.nix turns on.
      security.apparmor.enable = true;
      security.pki.certificateFiles = [ internet.certificate ];
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = import ./admin-ui-without-lab.nix lososPkgs.losos-admin-ui;
        git.enable = false;
        docker.enable = true;
        store.enable = true;
        ai.disable = false;
      }
      // lib.optionalAttrs after {
        # By itself only once the test says so (repair/script.py).
        repair.enable = true;
        repair.automatic = false;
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
      environment.etc."losos-test/notes.tar.gz".source = images.notes;
      environment.etc."losos-test/money.tar.gz".source = images.money;
      environment.etc."losos-test/wiki.tar.gz".source = images.wiki;
      virtualisation = {
        memorySize = 3584;
        cores = 2;
        diskSize = 4096;
        vlans = [ 1 ];
      };
    }
    // lib.optionalAttrs after { lososInternal.repair.authority = internet.certificate; };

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
    + "KEPT = '${internet.kept}'\n"
    + builtins.readFile ./patient-boot.py
    + builtins.readFile ./deployed/box.py
    + "PROJECT = ${if project then "True" else "False"}\n"
    + builtins.readFile ./repair/helpers.py
    + lib.optionalString after (builtins.readFile ./repair/project.py)
    + lib.optionalString (project || !after) (builtins.readFile ./repair/script.py);
}
