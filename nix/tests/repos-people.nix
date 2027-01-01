# nixos-test-vms config for sharing a repository with a person of this box or
# of a paired one (admin-ui/app/src/repos/collaborators.tsx,
# backend/src/http/chat/mesh_people.rs, modules/hivemind.nix).
#
# teambox (Matus and Jana) and kitchenbox (Eva) are two boxes on one LAN. What
# only two booted boxes can show:
#
#   1. before they are paired, teambox offers its own people alone;
#   2. once they are, each box names its people to the other over hivemind,
#      and teambox offers Eva with her box; Mail's and Chat's pickers do not;
#   3. Jana, added after the box started and never signed in to LosOS Repos,
#      can be given a repository all the same;
#   4. in the browser, Matus types a part of Eva's name, picks her and adds
#      her, and she has the repository under eva@kitchenbox.local;
#   5. Jana's Invited page (admin-ui/app/src/repos/invited.tsx) lists the
#      private repository Matus gave her, and neither her own nor the one
#      everyone on the box can read.
#
# With LOSOS_REPOS_OLD_UI (a losos-admin-ui from before), the same page before
# this change is pictured first.
{
  pkgs,
  lososPkgs ? import ../packages.nix { inherit pkgs; },
}:

let
  screens = import ./screens { inherit pkgs; };
  ui = lososPkgs.losos-admin-ui;
  boxes = [
    "teambox"
    "kitchenbox"
  ];
  names =
    nodes:
    pkgs.lib.concatMapStringsSep "\n" (
      n: "${nodes.${n}.networking.primaryIPAddress} ${n}.local"
    ) boxes;

  box =
    name:
    { nodes, ... }:
    {
      imports = [
        ./patient.nix
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/chat.nix
        ../../modules/hivemind.nix
        ../../modules/repos.nix
        ../../modules/config-repo.nix
      ];
      losos = {
        hostName = name;
        tpm.enable = false;
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        hivemind.package = lososPkgs.losos-hivemind;
        admin.ui = ui;
        git.enable = name == "teambox";
        # What runs hivemind.
        sharingMyStorage = true;
      };
      networking.hostName = name;
      networking.extraHosts = names nodes;
      users.users.notshared = {
        isNormalUser = true;
        uid = 1000;
        group = "notshared";
        homeMode = "700";
      };
      users.groups.notshared.gid = 1000;
      environment.systemPackages = [
        pkgs.jq
        pkgs.curl
        lososPkgs.losos-hivemind
      ];
      virtualisation = {
        memorySize = 2048;
        cores = 2;
        diskSize = 4096;
        vlans = [ 1 ];
      };
    };
in
pkgs.testers.nixosTest {
  name = "losos-repos-people";
  globalTimeout = 3 * 3600;

  nodes = {
    teambox = box "teambox";
    kitchenbox = box "kitchenbox";
    laptop =
      { nodes, lib, ... }:
      {
        imports = [
          ./patient.nix
          screens.browser
        ];
        networking.extraHosts = names nodes;
        environment.systemPackages = [
          pkgs.curl
          pkgs.jq
        ];
        virtualisation.vlans = [ 1 ];
        virtualisation.memorySize = lib.mkForce 3072;
      };
  };

  testScript =
    import ./repos/graph.nix
    + ''
      UI = "${ui}"
    ''
    + builtins.readFile ./patient-boot.py
    + builtins.readFile ./repos-people.py;
}
