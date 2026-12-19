# The coexistence gate: local k3s and the Docker Swarm mesh on one box.
#
# modules/cluster.nix runs a local k3s server (this box's Nextcloud and
# kindashared apps) beside the mesh, which is now Docker Swarm, not a second
# Kubernetes distribution. The mesh joins the edge's Swarm manager; it has no
# kubelet, no embedded containerd and no CNI to collide with the local cluster.
# This test asserts the two layers coexist, the local workload keeps serving
# with the edge gone, and it comes back after a reboot taken while the edge is
# down.
#
# Two VMs:
#
#   edge       Docker Swarm manager on the mesh LAN.
#   appliance  local k3s (native containerd) + the mesh join unit (stubbed
#              enrolment, seeded token) from modules/cluster.nix.
#
# What is deliberately not covered: the real rootless daemons and the registrar
# round trip. nix/tests/edge-vm.nix and edge/registrar/tests/cluster_join.rs
# own those; this file is about the local cluster surviving independently.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  agentTokenValue = "test-mesh-agent-token-0123456789abcdef";
  proxyTokenValue = "test-proxy-token-0123456789abcdef";

  meshTokenFile = "/var/secrets/losos-mesh-token";
  proxyTokenFile = "/var/secrets/losos-proxy-token";

  applianceId = "losos-test-appliance";
  localNodeName = "losos-local";
  staticPodDir = "/var/lib/losos/k3s-static-pods";

  localKubeletPort = 10250;
  probePort = 8099;
  probeBanner = "losos-local-ok";

  probeImage = pkgs.dockerTools.buildImage {
    name = "test.local/losos-probe";
    tag = "local";
    copyToRoot = pkgs.buildEnv {
      name = "losos-probe-env";
      paths = with pkgs; [
        tini
        coreutils
        socat
      ];
    };
    config.Entrypoint = [
      "/bin/tini"
      "--"
      "/bin/sleep"
      "inf"
    ];
  };

  probeImageRef = "${probeImage.imageName}:${probeImage.imageTag}";
  yaml = pkgs.formats.yaml { };

  probePod = yaml.generate "losos-probe.yaml" {
    apiVersion = "v1";
    kind = "Pod";
    metadata = {
      name = "losos-probe";
      namespace = "kube-system";
      labels."losos.dev/workload" = "probe";
    };
    spec = {
      hostNetwork = true;
      dnsPolicy = "Default";
      priorityClassName = "system-node-critical";
      restartPolicy = "Always";
      containers = [
        {
          name = "probe";
          image = probeImageRef;
          imagePullPolicy = "Never";
          command = [
            "socat"
            "TCP4-LISTEN:${toString probePort},bind=127.0.0.1,fork,reuseaddr"
            "EXEC:echo ${probeBanner}"
          ];
          resources.limits.memory = "32Mi";
          securityContext = {
            allowPrivilegeEscalation = false;
            capabilities.drop = [ "ALL" ];
          };
        }
      ];
    };
  };
in

pkgs.testers.nixosTest {
  name = "losos-cluster-coexistence";

  nodes = {
    edge =
      { config, ... }:
      {
        environment.systemPackages = with pkgs; [
          docker
          jq
        ];

        virtualisation.docker.enable = true;

        systemd.services.swarm-init = {
          description = "initialise the test Docker Swarm manager";
          wantedBy = [ "multi-user.target" ];
          after = [ "docker.service" ];
          requires = [ "docker.service" ];
          path = [
            pkgs.docker
            pkgs.gnugrep
          ];
          script = ''
            if ! docker info --format '{{.Swarm.LocalNodeState}}' | grep -qx active; then
              docker swarm init \
                --advertise-addr ${config.networking.primaryIPAddress} \
                --listen-addr 0.0.0.0:2377
            fi
          '';
          serviceConfig = {
            Type = "oneshot";
            RemainAfterExit = true;
          };
        };

        networking.firewall.enable = false;

        virtualisation = {
          cores = 2;
          memorySize = 2048;
          diskSize = 8192;
        };
      };

    appliance =
      {
        config,
        lib,
        nodes,
        ...
      }:
      {
        imports = [
          ../../modules/options.nix
          ../../modules/cluster.nix
        ];

        losos = {
          edgeGateway = {
            tunnel.enable = true;
            inherit applianceId;
            tokenFile = proxyTokenFile;
            registrar.package = lososPkgs.losos-registrar;
          };
          cluster = {
            enable = true;
            # Swarm manager listens on 2377, not the old rke2 supervisor.
            serverAddr = "https://${nodes.edge.networking.primaryIPAddress}:2377";
            tokenFile = meshTokenFile;
          };
          workloads.pauseImage = probeImage;
          sharingMyStorage = true;
        };

        systemd.services.losos-mesh-join.script = lib.mkForce ''
          echo "mesh join stubbed by nix/tests/cluster-vm.nix; the token is a fixture"
        '';

        systemd.tmpfiles.rules = [
          "d /var/secrets 0700 root root - -"
          "f ${proxyTokenFile} 0600 root root - ${proxyTokenValue}"
          "f ${meshTokenFile} 0600 root root - ${agentTokenValue}"
          "d /var/lib/losos 0700 root root -"
          "L+ ${staticPodDir}/losos-probe.yaml - - - - ${probePod}"
        ];

        environment.systemPackages = with pkgs; [
          kubectl
          cri-tools
          containerd
          socat
        ];

        networking.firewall.enable = false;

        virtualisation = {
          cores = 4;
          memorySize = 4096;
          diskSize = 12288;
        };
      };
  };

  testScript = ''
    import json
    import re

    LOCAL_KUBECONFIG = "/etc/rancher/k3s/k3s.yaml"
    CRI_NS = "k8s.io"
    LOCAL_SOCK = "/run/containerd/containerd.sock"

    def kubectl_local(cmd):
        return f"KUBECONFIG={LOCAL_KUBECONFIG} kubectl {cmd}"

    def crictl(cmd):
        return f"crictl -r unix://{LOCAL_SOCK} -i unix://{LOCAL_SOCK} {cmd}"

    def containerd_procs(machine):
        scan = """
            for c in /proc/[0-9]*/cmdline; do
              d=$(dirname "$c")
              args=$(xargs -0 echo < "$c" 2>/dev/null) || continue
              [ -n "$args" ] || continue
              echo "$(basename "$d") $args"
            done
            true
        """
        procs = []
        for line in machine.succeed(scan).splitlines():
            fields = line.split()
            if len(fields) < 2 or fields[1].split("/")[-1] != "containerd":
                continue
            procs.append({"pid": fields[0], "line": line})
        return procs

    def cri_endpoint_flag(machine, unit):
        text = machine.succeed(f"systemctl cat {unit}")
        m = re.search(r"--container-runtime-endpoint[= ]+(\S+)", text)
        return m.group(1) if m else None

    PROBE = (
        "socat -t 5 TCP:127.0.0.1:${toString probePort} - < /dev/null "
        "| grep -q ${probeBanner}"
    )

    start_all()

    # 1. Edge Swarm manager and the appliance's local cluster come up.
    edge.wait_for_unit("swarm-init.service")
    assert edge.succeed("docker info --format '{{.Swarm.LocalNodeState}}'").strip() == "active"
    appliance.wait_for_unit("containerd.service")
    appliance.wait_for_unit("k3s.service")
    appliance.wait_for_unit("losos-mesh-join.service")
    appliance.wait_for_unit("k3s.service")

    # The join unit carries the rootless Docker socket and depends on the
    # dedicated daemon unit, even though its script is stubbed here.
    join_env = appliance.succeed("systemctl show -p Environment losos-mesh-join")
    assert "DOCKER_HOST=unix:///run/losos-docker/notshared/docker.sock" in join_env, join_env
    join_requires = appliance.succeed("systemctl show -p Requires losos-mesh-join")
    assert "losos-docker-notshared.service" in join_requires, join_requires

    # 2. The local node registers and uses the native containerd.
    appliance.wait_until_succeeds(kubectl_local("get node ${localNodeName}"), timeout=900)
    endpoint = cri_endpoint_flag(appliance, "k3s.service")
    assert endpoint == "unix:///run/containerd/containerd.sock", endpoint
    k3s_owned = [p for p in containerd_procs(appliance) if "/var/lib/rancher/k3s/" in p["line"]]
    assert not k3s_owned, f"k3s spawned an embedded containerd: {k3s_owned}"

    # 3. The local workload image is in the CRI namespace and the probe serves.
    appliance.wait_until_succeeds(
        crictl("images") + " | grep -q test.local/losos-probe", timeout=600
    )
    appliance.wait_for_open_port(${toString localKubeletPort})
    appliance.wait_until_succeeds(
        crictl("ps --state Running --name probe -q") + " | grep -q .",
        timeout=900,
    )
    appliance.wait_until_succeeds(PROBE, timeout=300)

    node = json.loads(appliance.succeed(kubectl_local("get node ${localNodeName} -o json")))
    ready = [c for c in node["status"]["conditions"] if c["type"] == "Ready"][0]
    assert ready["status"] != "True", ready

    # 4. Edge outage: the local workload keeps serving.
    edge.crash()
    appliance.succeed("systemctl is-active containerd.service")
    appliance.succeed("systemctl is-active k3s.service")
    appliance.succeed(kubectl_local("cluster-info"))
    appliance.succeed(PROBE)

    # 5. Reboot while the edge is still down: the local workload returns.
    appliance.shutdown()
    appliance.start()
    appliance.wait_for_unit("containerd.service", timeout=900)
    appliance.wait_for_unit("k3s.service", timeout=900)
    appliance.wait_for_unit("losos-mesh-join.service", timeout=900)
    appliance.wait_until_succeeds(
        crictl("ps --state Running --name probe -q") + " | grep -q .",
        timeout=900,
    )
    appliance.wait_until_succeeds(PROBE, timeout=300)
    appliance.succeed(kubectl_local("get node ${localNodeName}"))
  '';
}
