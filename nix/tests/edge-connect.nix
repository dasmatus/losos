# Connecting a box to the edge gateway of its own network, with every switch
# as a box ships: nothing but Connect on the Mesh page is needed. The machines
# are those of the box, edge, box demo (nix/demo/box-edge-box/machines.nix),
# less the switch "Reachable from outside your home"
# (losos.edgeGateway.tunnel.enable), which the demo turns on.
#
#   1. a box that only found the gateway keeps no link to it;
#   2. connected to one that is not there to answer, the box says so and its
#      settings stay its own; the gateway back, it is taken by itself;
#   3. the gateway lists the box as managed and sets an option on it, and the
#      box no longer takes that option itself;
#   4. through the link the gateway reaches its own calls and nothing else of
#      the box, and the edge publishes no name of it;
#   5. the box leaves: the link is gone and its settings are its own.
{
  pkgs,
  lososPkgs ? import ../packages.nix { inherit pkgs; },
}:

let
  inherit (pkgs) lib;
  machines = import ../demo/box-edge-box/machines.nix { inherit pkgs lososPkgs; };
  box = name: {
    imports = [
      (machines.box name)
      ../../modules/config-repo.nix
    ];
    losos.edgeGateway.tunnel.enable = lib.mkForce false;
    # No LosOS Repos in these VMs: changes are committed nowhere.
    losos.configRepo.enable = false;
  };
in
pkgs.testers.nixosTest {
  name = "losos-edge-connect";
  nodes = {
    boxa = box "boxa";
    boxb = box "boxb";
    inherit (machines) edge;
  };
  testScript = builtins.readFile ./edge-connect.py;
}
