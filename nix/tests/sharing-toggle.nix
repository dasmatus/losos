# "Share with this network's edge gateways" on two boxes with no edge at all
# (losos.sharingLocally, losos.edgeless, modules/docker/swarm-side.nix).
#
# The real lososd, hivemind, volume driver and rootless Docker, and nothing
# else set: neither box is in a mesh, and neither lists the other's key. The
# test checks:
#
#   1. the switch runs hivemind and the Swarm on each box;
#   2. once the owner has paired the boxes, they form one Swarm by
#      themselves, both as managers;
#   3. switched off on one box, that box drains, gives up its place and
#      stops both; the other goes on with the service, alone;
#   4. switched off on the last box too, its Swarm is set aside with the
#      service, and nothing starts it, not even a restart;
#   5. switched on again, that box has its service back and the other joins.
#
# Switching is what an Apply does: the next system in the profile, then its
# switch-to-configuration.
{ pkgs }:
let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  names = [
    "alpha"
    "beta"
  ];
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
  box =
    name:
    { nodes, lib, ... }:
    {
      imports = [
        ./patient.nix
        ../../modules/options.nix
        ../../modules/credentials.nix
        ../../modules/daemon.nix
        ../../modules/config-repo.nix
        ../../modules/edgeless.nix
        ../../modules/hivemind.nix
      ];
      losos = {
        hostName = name;
        edgeless = true;
        sharingLocally = lib.mkDefault true;
        tpm.enable = false;
        backend.package = lososPkgs.losos-ctl;
        hivemind.package = lososPkgs.losos-hivemind;
        docker.enable = true;
        docker.volumes.package = lososPkgs.losos-volumes;
      };
      specialisation.off.configuration.losos.sharingLocally = false;
      networking = {
        hostName = lib.mkForce name;
        firewall.allowedTCPPorts = [ 18080 ];
        # The test network has no mDNS; name every box as mDNS would.
        extraHosts = lib.concatMapStrings (n: ''
          ${nodes.${n}.networking.primaryIPAddress} ${n}.local
        '') names;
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
        pkgs.socat
      ];
      virtualisation = {
        memorySize = 2048;
        cores = 2;
      };
    };
in
pkgs.testers.runNixOSTest {
  name = "losos-sharing-toggle";
  globalTimeout = 2 * 3600;
  nodes = pkgs.lib.genAttrs names box;
  testScript = ''
    image = "${image}"
  ''
  + builtins.readFile ./patient-boot.py
  + builtins.readFile ./sharing-toggle.py;
}
