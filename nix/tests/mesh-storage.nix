# Multiple installations, one Docker Swarm mesh — as much of that claim as a
# VM harness can actually put to the test.
#
# Three VMs:
#
#   edge         Docker Swarm manager on the mesh LAN.
#   appliance_a  \
#   appliance_b   modules/options.nix + modules/cluster.nix with
#                losos.cluster.enable = true, each with its own name and
#                appliance id. These are the boxes that join one Swarm.
#
# What is asserted:
#
#   1. both appliances join the SAME Swarm: the edge's `docker node ls` lists
#      three active nodes (edge plus both appliances);
#   2. the two appliances can SEE EACH OTHER over the mesh LAN (eth1), the
#      path cross-node overlay traffic takes, in both directions.
#
# What this test cannot prove, so nobody reads it as proof:
#
#   The real mesh storage driver is not exercised here. This harness checks
#   the prerequisites — one Swarm, distinct node identities, and a working
#   path between the appliances — not a volume written on one box and read on
#   another. Firewalls are off, so reachability says something about the LAN,
#   not about the appliance's real port posture.
# The mesh join is stubbed as in cluster-vm.nix; tokens are fixtures and
# the script joins with the real `docker swarm join`.
# Local-only gate, like nix/tests/cluster-vm.nix.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  agentTokenValue = "test-mesh-agent-token-0123456789abcdef";
  proxyTokenValue = "test-proxy-token-0123456789abcdef";

  meshTokenFile = "/var/secrets/losos-mesh-token";
  proxyTokenFile = "/var/secrets/losos-proxy-token";

  applianceAId = "losos-storage-a";
  applianceBId = "losos-storage-b";
  nodeA = applianceAId;
  nodeB = applianceBId;

  mkAppliance =
    { applianceId, peerName }:
    {
      config,
      lib,
      nodes,
      ...
    }:
    let
      peerIP = nodes.${peerName}.networking.primaryIPAddress;
    in
    {
      imports = [
        ../../modules/options.nix
        ../../modules/cluster.nix
      ];

      networking.hostName = applianceId;

      losos = {
        edgeGateway = {
          tunnel.enable = true;
          inherit applianceId;
          tokenFile = proxyTokenFile;
          registrar.package = lososPkgs.losos-registrar;
        };
        cluster = {
          enable = true;
          nodeName = applianceId;
          serverAddr = "https://${nodes.edge.networking.primaryIPAddress}:2377";
          tokenFile = meshTokenFile;
        };
      };

      # Harness stand-in for the registrar join, keeping cluster.nix's unit
      # ordering and Requires wiring; modules/docker.nix provides the real
      # rootless daemon and socket.
      systemd.services.losos-mesh-join.script = lib.mkForce ''
        echo "mesh join stubbed by nix/tests/mesh-storage.nix; the token is a fixture"
      '';

      systemd.tmpfiles.rules = [
        "d /var/secrets 0700 root root - -"
        "f ${proxyTokenFile} 0600 root root - ${proxyTokenValue}"
        "f ${meshTokenFile} 0600 root root - ${agentTokenValue}"
      ];

      environment.etc."losos-test-peer-ip".text = "${peerIP}\n";
      environment.etc."losos-test-edge-ip".text =
        "${nodes.edge.networking.primaryIPAddress}\n";

      environment.systemPackages = with pkgs; [
        docker
        iputils
      ];

      virtualisation = {
        cores = 2;
        memorySize = 2048;
        diskSize = 8192;
      };

      networking.firewall.enable = false;
    };
in

pkgs.testers.nixosTest {
  name = "losos-mesh-storage";

  nodes = {
    edge =
      { config, ... }:
      {
        environment.systemPackages = with pkgs; [ docker ];

        virtualisation.docker.enable = true;

        systemd.services.swarm-init = {
          description = "initialise the test Docker Swarm manager";
          wantedBy = [ "multi-user.target" ];
          after = [ "docker.service" ];
          # Under emulation Docker's first start can time out: try again after it.
          wants = [ "docker.service" ];
          path = [ pkgs.docker pkgs.gnugrep ];
          script = ''
            if ! docker info --format '{{.Swarm.LocalNodeState}}' | grep -qx active; then
              docker swarm init \
                --advertise-addr ${config.networking.primaryIPAddress} \
                --listen-addr 0.0.0.0:2377
            fi
            docker network inspect losos-mesh >/dev/null 2>&1 || docker network create --driver overlay --opt encrypted --attachable losos-mesh
          '';
          serviceConfig = {
            Type = "oneshot";
            RemainAfterExit = true;
            Restart = "on-failure";
            RestartSec = 5;
          };
        };

        environment.etc."losos-test-edge-ip".text =
          "${config.networking.primaryIPAddress}\n";

        networking.firewall.enable = false;

        virtualisation = {
          cores = 2;
          memorySize = 2048;
          diskSize = 8192;
        };
      };

    appliance_a = mkAppliance {
      applianceId = applianceAId;
      peerName = "appliance_b";
    };

    appliance_b = mkAppliance {
      applianceId = applianceBId;
      peerName = "appliance_a";
    };
  };

  testScript = ''
    import json

    NODE_A = "${nodeA}"
    NODE_B = "${nodeB}"

    start_all()

    edge.wait_for_unit("swarm-init.service")
    token = edge.succeed("docker swarm join-token -q worker").strip()
    edge_ip = edge.succeed("cat /etc/losos-test-edge-ip").strip()

    for m in (appliance_a, appliance_b):
        m.wait_for_unit("losos-docker-mesh.service")
        m.wait_until_succeeds("test -S /run/losos-docker/mesh/docker.sock", timeout=120)
        m.wait_for_unit("losos-mesh-join.service")
        m.succeed(
            "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock "
            f"docker swarm join --token {token} {edge_ip}:2377"
        )
        m.wait_until_succeeds(
            "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock "
            "docker info --format '{{.Swarm.LocalNodeState}}' | grep -qx active",
            timeout=120,
        )

    with subtest("both appliances join the same Swarm as the edge"):
        for name in (NODE_A, NODE_B):
            edge.wait_until_succeeds(
                f"docker node ls --format '{{{{.Hostname}}}}' | grep -qx {name}",
                timeout=120,
            )
        count = edge.succeed("docker node ls -q | wc -l").strip()
        assert count == "3", f"expected edge plus two appliances, got {count} nodes"
        print("swarm nodes:", edge.succeed("docker node ls"))
        network = json.loads(edge.succeed("docker network inspect losos-mesh --format '{{json .}}'"))
        # `--opt encrypted` has no value: Docker encrypts when the key is there.
        assert network["Driver"] == "overlay" and network["Attachable"] and "encrypted" in network["Options"], network

    with subtest("the two appliances can see each other over the mesh LAN"):
        ip_of_b = appliance_a.succeed("cat /etc/losos-test-peer-ip").strip()
        ip_of_a = appliance_b.succeed("cat /etc/losos-test-peer-ip").strip()
        assert ip_of_a and ip_of_b and ip_of_a != ip_of_b, (
            f"peer fixtures are missing or identical: {ip_of_a!r}, {ip_of_b!r}"
        )
        appliance_a.wait_until_succeeds(f"ping -c 1 -W 2 {ip_of_b}", timeout=60)
        appliance_b.wait_until_succeeds(f"ping -c 1 -W 2 {ip_of_a}", timeout=60)
        edge.succeed(f"ping -c 1 -W 2 {ip_of_a}")
        edge.succeed(f"ping -c 1 -W 2 {ip_of_b}")
  '';
}
