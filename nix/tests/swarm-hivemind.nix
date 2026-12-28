# Docker Swarm over hivemind (backend/src/docker/hive.rs, modules/autoprovision.nix).
#
# Three boxes with the real lososd, hivemind and the mesh's rootless Docker
# (docker-mesh), in the mesh (losos.cluster.enable) with no edge. Nobody
# types a token. The test checks:
#
#   1. once paired over hivemind and trusting each other's mesh keys, the
#      boxes form ONE Swarm by themselves: each may start one before it
#      hears the others, then the lone empty ones leave theirs and join the
#      lowest-named box's as managers (three keep Raft's quorum);
#   2. a box left a worker beside the dead manager entry of a failed join is
#      promoted once it offers its node, so three managers are back;
#   3. a service replicated over the Swarm answers on every box;
#   4. the managers label each box's node from its offer (losos.box, .kvm,
#      .sharing), and the mesh daemon carries its losos.node engine label;
#   5. a box going down (losos-swarm-drain stopped, as a shutdown does) is
#      drained first: its task moves, then it comes back active;
#   6. a box whose Swarm key is gone gives up its locked copy and joins the
#      others again, as a manager;
#   7. a box whose join Docker gave up on, once its answer had timed out,
#      leaves what is left of it and joins again;
#   8. a box whose Docker hangs while it leaves the Swarm is back in it by
#      itself, with no one to restart Docker;
#   9. a box switched off mid-run: the Swarm keeps its quorum and moves the
#      task the dead box ran to a living one, which answers.
#
# The service keeps no data; swarm-volumes.nix is the test for one that does.
{ pkgs }:

let
  boxes = import ./swarm-box.nix { inherit pkgs; };
  image = pkgs.dockerTools.buildImage {
    name = "tiny";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [
      "/bin/sh"
      "-c"
      "hostname > /index.html && exec /bin/httpd -f -p 18080 -h /"
    ];
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-swarm-hivemind";
  nodes = pkgs.lib.genAttrs boxes.names boxes.box;

  testScript = ''
    image = "${image}"
  ''
  + builtins.readFile ./swarm-boxes.py
  + builtins.readFile ./swarm-hivemind.py;
}
