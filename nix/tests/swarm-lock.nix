# The mesh Swarm locks at rest (backend/src/docker/lock.rs,
# modules/docker/lock.nix).
#
# One box with a TPM and the real lososd, outside the mesh, so docker-mesh
# starts only when lososd is asked for a Swarm. The test checks:
#
#   1. a Swarm started through lososd gets autolock by itself, and its key is
#      sealed to the chip, in the store and nowhere else on the disk;
#   2. the lock is real: with lososd stopped, a restarted daemon answers
#      `locked` and lists no service;
#   3. lososd opens it again after a restart, a crash and a reboot, and the
#      service the Swarm ran is still there and answers;
#   4. with the key gone the Swarm stays locked, the API says so, and the
#      owner can leave it and start another, which locks too.
#
# Several boxes, one losing its key and joining again, are
# swarm-hivemind.nix's; an edge's own lock is edge-swarm-join.nix's.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  image = pkgs.dockerTools.buildImage {
    name = "tiny";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [
      "/bin/sh"
      "-c"
      "echo still-here > /index.html && exec /bin/httpd -f -p 18080 -h /"
    ];
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-swarm-lock";

  nodes.box =
    { ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/credentials.nix
        ../../modules/daemon.nix
        ../../modules/config-repo.nix
      ];
      losos = {
        hostName = "box";
        tpm.enable = true;
        backend.package = lososPkgs.losos-ctl;
        docker.enable = true;
        cluster.nodeName = "riverbox";
      };
      # pasta copies the default route's interface into the daemon's
      # namespace: make that the LAN, as on a real box.
      networking = {
        useDHCP = false;
        interfaces.eth0.useDHCP = false;
        defaultGateway = {
          address = "192.168.1.254";
          interface = "eth1";
        };
      };
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
      ];
      virtualisation = {
        tpm.enable = true;
        memorySize = 2048;
        cores = 2;
      };
    };

  testScript = ''
    image = "${image}"
  ''
  + builtins.readFile ./swarm-lock.py;
}
