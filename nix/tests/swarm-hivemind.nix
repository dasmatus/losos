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
#   7. a box switched off mid-run: the Swarm keeps its quorum and moves the
#      task the dead box ran to a living one, which answers.
#
# What it does not prove: the service is stateless. No data moves with it;
# volumes replicated over hivemind are not built yet.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  names = [
    "alpha"
    "beta"
    "gamma"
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
        ../../modules/options.nix
        ../../modules/credentials.nix
        ../../modules/hivemind.nix
        ../../modules/daemon.nix
        ../../modules/config-repo.nix
        ../../modules/autoprovision.nix
      ];
      losos = {
        hostName = name;
        tpm.enable = false;
        hivemind.package = lososPkgs.losos-hivemind;
        backend.package = lososPkgs.losos-ctl;
        autoprovision.enable = true;
        autoprovision.box = name;
        docker.enable = true;
        cluster.enable = true;
        cluster.nodeName = name;
      };
      networking = {
        hostName = lib.mkForce name;
        # The test network has no mDNS; name every box as mDNS would.
        # The test's web service. On a real box Traefik holds the apps' ports.
        firewall.allowedTCPPorts = [ 18080 ];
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
      # The configuration repository the installer leaves behind.
      systemd.services.config-tree = {
        wantedBy = [ "multi-user.target" ];
        before = [ "lososd.service" ];
        unitConfig.ConditionPathExists = "!/etc/nixos/.git";
        serviceConfig.Type = "oneshot";
        path = [ pkgs.git ];
        script = ''
          mkdir -p /etc/nixos/modules
          cd /etc/nixos
          printf '{ ... }:\n{\n  losos.hostName = "mesh";\n}\n' > modules/overrides.nix
          git init -q -b main
          git add -A
          git -c user.name=LosOS -c user.email=losos@box.local commit -qm "The box as installed"
        '';
      };
      environment.systemPackages = [
        pkgs.socat
        pkgs.curl
        pkgs.jq
      ];
      virtualisation = {
        memorySize = 2048;
        cores = 2;
      };
    };
in
pkgs.testers.runNixOSTest {
  name = "losos-swarm-hivemind";
  nodes = pkgs.lib.genAttrs names box;

  testScript = ''
    image = "${image}"
  '' + builtins.readFile ./swarm-hivemind.py;
}
