# A box joins the Docker Swarm of a real edge.
#
# Two machines with the published modules: an edge whose registrar hands out
# the worker token of its own Swarm, and a box in its mesh
# (losos.cluster.enable). No token is typed. The test checks:
#
#   1. the edge starts a Swarm and writes the worker token;
#   2. the box asks /cluster/join with its edge token and becomes a worker;
#   3. a service the edge schedules on workers runs on the box and answers;
#   4. the edge's Swarm locks at rest, and the edge opens it again when its
#      daemon was killed;
#   5. a box that lost its Docker state and its token joins again under the
#      same name.
#
# The refusals are edge/registrar/tests/cluster_join.rs.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  edgeToken = "/var/secrets/losos-proxy-token";
  image = pkgs.dockerTools.buildImage {
    name = "tiny";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [
      "/bin/sh"
      "-c"
      "echo from-the-box > /index.html && exec /bin/httpd -f -p 18080 -h /"
    ];
  };
  common =
    { ... }:
    {
      imports = [ ../../modules/options.nix ];
      systemd.tmpfiles.rules = [
        "d /var/secrets 0700 root root - -"
        "f ${edgeToken} 0600 root root - test-edge-token-0123456789abcdef"
      ];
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
      virtualisation = {
        memorySize = 1536;
        cores = 2;
      };
    };
in

pkgs.testers.runNixOSTest {
  name = "losos-edge-swarm-join";

  nodes.edge =
    { config, ... }:
    {
      imports = [
        common
        ../../modules/edge.nix
      ];
      _module.args.self.packages.x86_64-linux.losos-registrar = lososPkgs.losos-registrar;
      losos.edgeGateway = {
        enable = true;
        acmeEmail = "test@losos.cfd";
        registrarApiBind = "0.0.0.0";
        registrarApiPort = 8443;
        cluster.enable = true;
        cluster.advertiseAddr = config.networking.primaryIPAddress;
        tenants.riverbox = {
          hostname = "riverbox.losos.cfd";
          tokenFile = edgeToken;
          cluster = true;
        };
      };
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
      # The box's own zone (modules/configuration.nix) travels with the join.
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
          tokenFile = edgeToken;
          registrar.package = lososPkgs.losos-registrar;
        };
      };
      networking.firewall.allowedTCPPorts = [ 18080 ];
      environment.systemPackages = [ pkgs.curl ];
    };

  testScript = ''
    image = "${image}"
  ''
  + builtins.readFile ./edge-swarm-join.py;
}
