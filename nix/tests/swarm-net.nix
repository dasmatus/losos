# Swarm networking on rootless Docker (modules/docker/swarm-net.nix,
# backend/plugins/swarmnet): overlay networks, the routing mesh and Swarm DNS.
#
# Three boxes with the real lososd, its plugins and their own firewall, in
# one Swarm started and joined through lososd's API: `a` manages, `b` and `c`
# work. `c` never runs a task of the service, so what it answers came over
# an overlay. It is outside the mesh too, so its daemon starts, and its ports
# open, when it joins. The test checks:
#
#   0. a Swarm made the way an older LosOS made it, its encrypted overlay
#      included, reaches across boxes once the daemons were started again;
#   1. names: the service's address and each task's, from another box;
#   2. the service address and the published port reach both tasks,
#      the port on every box, `c` included;
#   3. between boxes everything is WireGuard: no VXLAN and none of the
#      service's words on the wire, and only Swarm's own boxes as peers;
#   4. large answers arrive whole, over one made with `--opt encrypted` too;
#   5. the tasks change, the service is made again on the same port, a
#      daemon restarts with an old Swarm's address, a box dies: the next
#      requests go to the tasks that are there;
#   6. root puts the data path in the daemon's namespace alone, whatever
#      process the daemon's user names;
#   7. a forged packet for an encrypted overlay is dropped.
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
      ''
        mkdir -p /www && echo "salmon $(hostname)" > /www/index.html
        dd if=/dev/urandom of=/www/big bs=1M count=8 2>/dev/null
        md5sum < /www/big > /www/sum
        exec /bin/httpd -f -p 18080 -h /www
      ''
    ];
  };

  box =
    { lib, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/credentials.nix
        ../../modules/daemon.nix
        ../../modules/config-repo.nix
        ./patient.nix
      ];
      losos = {
        tpm.enable = false;
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        docker.enable = true;
        cluster.enable = true;
      };
      # The kernel the box runs (modules/boot.nix).
      boot.kernelPackages = pkgs.linuxPackages_latest;
      networking = {
        # The firewall is as shipped: the published port opens by itself
        # (modules/docker/ports.nix).
        # pasta copies the default route's interface into the daemon's
        # namespace: make that the LAN, as on a real box.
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
        pkgs.nftables
        pkgs.tcpdump
      ];
      environment.etc."tiny.tar".source = image;
      virtualisation = {
        memorySize = 2048;
        cores = 2;
      };
    };
in
pkgs.testers.runNixOSTest {
  name = "losos-swarm-net";
  nodes = {
    a = box;
    b = box;
    c =
      { lib, ... }:
      {
        imports = [ box ];
        losos.cluster.enable = lib.mkForce false;
      };
  };
  testScript = builtins.readFile ./patient-boot.py + builtins.readFile ./swarm-net.py + builtins.readFile ./swarm-net-forged.py;
}
