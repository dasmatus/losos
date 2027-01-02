# The edge gateway on a machine with 512 MB.
#
# `edge` is the gateway as its image ships it, `box` a machine in its mesh: it
# joins the gateway's Swarm and its page is reached through the tunnel. The
# script reads the gateway's memory at rest and under load, and fails when
# the kernel had to kill anything.
#
#   nix build .#checks.x86_64-linux.losos-edge-memory -L
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  token = "/var/secrets/losos-proxy-token";
  common = {
    imports = [ ../../modules/options.nix ./patient.nix ];
    systemd.tmpfiles.rules = [
      "d /var/secrets 0700 root root - -"
      "f ${token} 0600 root root - test-edge-token-0123456789abcdef"
    ];
    networking = {
      useDHCP = false;
      interfaces.eth0.useDHCP = false;
      defaultGateway = {
        address = "192.168.1.254";
        interface = "eth1";
      };
    };
    virtualisation.cores = 2;
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-edge-memory";

  nodes.edge =
    { lib, ... }:
    {
      imports = [
        common
        ../../modules/cache.nix
        ../../modules/edge.nix
        ../../modules/edge-credentials.nix
        ../../modules/edge-vms.nix
        ../../modules/edge-inference.nix
        ../../modules/edge-gateway.nix
        ../../modules/edge-hidden.nix
        ../../modules/edge-exit.nix
        ../../modules/logs.nix
      ];
      _module.args.self.packages.x86_64-linux = {
        inherit (lososPkgs) losos-registrar;
        losos-admin-ui = pkgs.runCommand "ui" { } "mkdir -p $out/manage; echo hi > $out/manage/index.html";
      };
      users.users.root.initialPassword = lib.mkForce null;
      losos.edgeGateway = {
        appliance.enable = true;
        registrarApiPort = 8443;
        tenants.riverbox = {
          hostname = "riverbox.losos.cfd";
          tokenFile = token;
          cluster = true;
        };
      };
      environment.systemPackages = [ pkgs.jq ];
      virtualisation.memorySize = 512;
      # A kill is the finding, not a reason to restart.
      boot.kernel.sysctl."vm.panic_on_oom" = lib.mkForce 0;
    };

  nodes.box =
    { nodes, ... }:
    let
      edge = nodes.edge.networking.primaryIPAddress;
    in
    {
      imports = [
        common
        ../../modules/cluster.nix
        ../../modules/credentials.nix
        ../../modules/proxy.nix
      ];
      networking.hosts.${edge} = [ "riverbox.losos.cfd" ];
      # The box's own zone travels with the join.
      time.timeZone = "Europe/Berlin";
      losos = {
        hostName = "riverbox";
        cluster.enable = true;
        cluster.serverAddr = "${edge}:2377";
        edgeGateway = {
          tunnel.enable = true;
          tunnelEndpoint = "${edge}:2333";
          registrarUrl = "http://${edge}:8443";
          hostname = "riverbox.losos.cfd";
          applianceId = "riverbox";
          tokenFile = token;
          registrar.package = lososPkgs.losos-registrar;
        };
      };
      services.nginx = {
        enable = true;
        virtualHosts.front = {
          default = true;
          root = "/srv/front";
        };
      };
      environment.systemPackages = [ pkgs.hey pkgs.jq ];
      virtualisation.memorySize = 1536;
    };

  testScript = builtins.readFile ./edge-memory.py;
}
