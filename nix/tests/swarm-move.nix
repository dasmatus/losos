# An upgraded box brings the mesh's Swarm along (modules/docker/swarm-move.nix).
#
# One box that carries a Swarm where older versions had it, on the owner's
# Docker. It checks:
#
#   1. on a running box the Swarm moves to docker-mesh with its id, its join
#      token and its service, whose task runs there;
#   2. the owner's Docker, and a unit that needs it, are up again;
#   3. a Swarm the owner's Docker has for itself, on loopback, stays;
#   4. a docker-mesh in a Swarm of its own keeps it;
#   5. a box that left the mesh sets the old Swarm aside, docker-mesh's
#      as well, so the daemon does not bring it back;
#   6. off the mesh, a Swarm marked as the LAN's comes back at boot, any
#      other is set aside.
{ pkgs }:

let
  image = pkgs.dockerTools.buildImage {
    name = "tiny";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [
      "/bin/sleep"
      "1000000"
    ];
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-swarm-move";
  nodes.box = { lib, ... }: {
    imports = [ ../../modules/options.nix ];
    virtualisation = {
      memorySize = 2048;
      cores = 2;
    };
    # pasta needs a default route to copy (see docker-accounts.nix).
    networking = {
      useDHCP = false;
      interfaces.eth0.useDHCP = false;
      defaultGateway = {
        address = "192.168.1.254";
        interface = "eth1";
      };
      firewall.enable = false;
    };
    losos.docker = {
      enable = true;
      mesh = true;
    };
    # The same box, no longer in the mesh.
    specialisation.left.configuration.losos.docker.mesh = lib.mkForce false;
    users.users.notshared = {
      isNormalUser = true;
      uid = 1000;
    };
    # Stands for an app on the owner's Docker.
    systemd.services.rides-along = {
      wantedBy = [ "multi-user.target" ];
      requires = [ "losos-docker-notshared.service" ];
      after = [ "losos-docker-notshared.service" ];
      serviceConfig.ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
    };
  };
  testScript = ''
    image = "${image}"
  ''
  + builtins.readFile ./swarm-move.py;
}
