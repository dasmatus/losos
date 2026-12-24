# Jobs on the owner's own boxes (backend/src/jobs/): run-once containers on
# the Docker Swarm two boxes form, with no edge.
#
# alpha manages the Swarm and beta is a worker. Everything goes through
# alpha's lososd (/api/jobs), as the Jobs section of Settings › Mesh does:
#
#   1. a job sent to beta runs there, and its output and exit code come back;
#   2. inside it there is no network but lo, the files are read-only apart
#      from /tmp, and it is not root;
#   3. a job over its time limit is stopped, and so is one its owner stops,
#      and their services and containers are gone;
#   4. the record and the output outlive a restart of lososd;
#   5. a worker, which manages no Swarm, says so.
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
      "echo hello from $HOSTNAME"
    ];
  };

  box =
    name:
    { lib, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/credentials.nix
        ../../modules/daemon.nix
      ];
      losos = {
        hostName = name;
        tpm.enable = false;
        backend.package = lososPkgs.losos-ctl;
        cluster.nodeName = name;
        docker = {
          enable = true;
          mesh = true;
        };
      };
      networking = {
        hostName = lib.mkForce name;
        # pasta copies the default route's interface into the daemon's
        # namespace: make that the LAN, as on a real box.
        useDHCP = false;
        interfaces.eth0.useDHCP = false;
        defaultGateway = {
          address = "192.168.1.254";
          interface = "eth1";
        };
        firewall.allowedTCPPorts = [ 2377 ];
      };
      environment.systemPackages = [ pkgs.curl ];
      virtualisation = {
        memorySize = 2048;
        cores = 2;
      };
    };
in
pkgs.testers.runNixOSTest {
  name = "losos-swarm-jobs";
  nodes = {
    alpha = box "alpha";
    beta = box "beta";
  };
  testScript = ''
    image = "${image}"
  '' + builtins.readFile ./swarm-jobs.py;
}
