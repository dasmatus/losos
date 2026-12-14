# Multiple installations, one shared mesh storage pool — as much of that claim
# as a VM harness can actually put to the test.
#
# Three VMs:
#
#   edge         services.rke2 role = server, the mesh control plane. Hand-rolled
#                rather than modules/edge.nix for the same reason
#                nix/tests/cluster-vm.nix does: the real edge also deploys
#                Longhorn through autoDeployCharts and brings Traefik, ACME, the
#                tunnel and the registrar, none of which is what this test asks.
#   appliance_a  \
#   appliance_b   modules/options.nix + modules/cluster.nix with
#                losos.cluster.enable = true, each with its own node name and
#                appliance id. These are the two boxes whose disks would become
#                replicas of one Longhorn pool.
#
# ── What is asserted ─────────────────────────────────────────────────────────
#
#   1. both agents REGISTER IN THE SAME CLUSTER: the edge's apiserver lists two
#      distinct node objects with the two configured names;
#   2. both nodes carry node.longhorn.io/create-default-disk=true — the exact
#      label modules/cluster.nix sets and the one the edge's Longhorn chart uses
#      to decide which nodes get a disk. nix/tests/invariants.nix asserts the
#      same string at eval time; this asserts it survives into a live cluster;
#   3. the two appliances can SEE EACH OTHER over the mesh LAN (eth1), the path
#      cross-node replica traffic would take, in both directions. The address
#      pinged is tied to the InternalIP the apiserver registered for that node.
#
# ── What this test cannot prove, so nobody reads it as proof ────────────────
#
#   There is no Longhorn chart in this harness. The edge here is a stock rke2
#   server with no autoDeployCharts, so no Longhorn controller, Disk CR, Replica
#   CR or volume exists, and nothing attaches a volume to two nodes. Real disk
#   creation and cross-node volume replication are therefore NOT exercised: a
#   passing run does not mean a volume written on one appliance can be read on
#   the other, and no assertion below pretends otherwise. What is asserted is
#   the strongest feasible thing — the prerequisites Longhorn needs before it
#   can do any of that: one shared cluster, the disk-contribution label on both
#   contributing nodes, and a working path between them.
#
#   The reachability check is made with the appliances' firewalls turned off.
#   That makes it a statement about the mesh LAN, NOT about the real appliance
#   firewall posture: modules/cluster.nix opens no inbound Longhorn ports today,
#   the gap nix/tests/cluster-vm.nix names in its "does NOT cover" section.
#   Ignoring that distinction here is deliberate and is exactly why this test
#   stops short of any replication claim.
#
# The mesh join (losos-mesh-join.service) is stubbed as in
# nix/tests/cluster-vm.nix: rke2-agent Requires it and this harness has no
# registrar, so its script becomes a success and the node token is seeded as a
# fixture. The join route itself is covered by edge/registrar/tests/cluster_join.rs
# and nix/tests/edge-vm.nix.
#
# Local-only gate, like nix/tests/cluster-vm.nix: an rke2 server plus two
# airgap-importing agents cannot fit CI's 10-minute cap.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  # One agent token value, two files, one binding: the edge's agentTokenFile
  # and the token losos-mesh-join would have fetched, so they cannot drift.
  agentTokenValue = "test-mesh-agent-token-0123456789abcdef";
  proxyTokenValue = "test-proxy-token-0123456789abcdef";

  agentTokenFile = "/var/secrets/losos-mesh-agent-token";
  meshTokenFile = "/var/secrets/losos-mesh-token";
  proxyTokenFile = "/var/secrets/losos-proxy-token";

  # Unique per appliance, both as the registrar key and as the mesh node name.
  # cluster.nix rejects the stock "mattbox" name precisely because the second
  # box to join would collide permanently (options.nix defaults nodeName to
  # applianceId, but the node name is stated here so the two cannot be confused).
  applianceAId = "losos-storage-a";
  applianceBId = "losos-storage-b";
  nodeA = applianceAId;
  nodeB = applianceBId;

  rke2ImageArch = if pkgs.stdenv.hostPlatform.isAarch64 then "arm64" else "amd64";
  rke2Images = [
    pkgs.rke2."images-core-linux-${rke2ImageArch}-tar-zst"
    pkgs.rke2."images-canal-linux-${rke2ImageArch}-tar-zst"
  ];

  # One module body for two otherwise identical appliances; only the id and the
  # peer differ. Keeping the shared settings in one place is the point: a future
  # edit cannot give one box the label plumbing and not the other.
  mkAppliance =
    { applianceId, peerName }:
    {
      config,
      lib,
      nodes,
      ...
    }:
    let
      # The peer's eth1 address, written into the guest as a fixture so the
      # testScript can ping it without depending on /etc/hosts or `ip` output.
      peerIP = nodes.${peerName}.networking.primaryIPAddress;
    in
    {
      imports = [
        ../../modules/options.nix
        ../../modules/cluster.nix
      ];

      # Only the mesh half of cluster.nix is turned on. The local k3s cluster,
      # its native containerd and the probe image are deliberately left out —
      # nix/tests/cluster-vm.nix owns that question, and dragging it in here
      # would add two runtimes per box to a test about storage prerequisites.
      losos = {
        edgeGateway = {
          tunnel.enable = true; # asserted by cluster.nix when the mesh is enabled
          inherit applianceId;
          tokenFile = proxyTokenFile;
          registrar.package = lososPkgs.losos-registrar;
        };
        cluster = {
          enable = true;
          nodeName = applianceId;
          # Registration is on the supervisor port, never the apiserver's 6443.
          # By IP, not hostname: agents validate the server certificate.
          serverAddr = "https://${nodes.edge.networking.primaryIPAddress}:9345";
          tokenFile = meshTokenFile;
        };
      };

      # Harness artifact, as in cluster-vm.nix: eth1 is the inter-VM LAN, so
      # pin the agent to it rather than let canal pick the eth0 address that
      # every VM shares.
      services.rke2.nodeIP = config.networking.primaryIPAddress;

      # nodeLabel (including node.longhorn.io/create-default-disk=true) comes
      # from modules/cluster.nix; nothing here restates it. The whole point of
      # this test is to observe what that module actually put on the node.
      systemd.services.losos-mesh-join.script = lib.mkForce ''
        echo "mesh join stubbed by nix/tests/mesh-storage.nix; the token is a fixture"
      '';

      systemd.tmpfiles.rules = [
        "d /var/secrets 0700 root root - -"
        "f ${proxyTokenFile} 0600 root root - ${proxyTokenValue}"
        # What losos-mesh-join would have fetched from the edge registrar.
        "f ${meshTokenFile} 0600 root root - ${agentTokenValue}"
      ];

      environment.etc."losos-test-peer-ip".text = "${peerIP}\n";

      environment.systemPackages = with pkgs; [
        kubectl
        jq
        iputils # ping, for the appliance-to-appliance reachability assertion
      ];

      # See the limitation note in the header: this is so reachability says
      # something about the mesh LAN, not about a Longhorn port set that does
      # not exist in modules/cluster.nix yet.
      networking.firewall.enable = false;

      virtualisation = {
        cores = 4;
        memorySize = 4096;
        diskSize = 8192;
      };
    };
in

pkgs.testers.nixosTest {
  name = "losos-mesh-storage";

  nodes = {
    edge =
      { config, ... }:
      {
        environment.systemPackages = with pkgs; [
          kubectl
          jq
        ];

        services.rke2 = {
          enable = true;
          role = "server";
          package = pkgs.rke2;
          inherit agentTokenFile;
          cni = "canal";
          nodeIP = config.networking.primaryIPAddress;
          images = rke2Images;
          disable = [
            "rke2-coredns"
            "rke2-metrics-server"
            "rke2-ingress-nginx"
            "rke2-snapshot-controller"
            "rke2-snapshot-controller-crd"
            "rke2-snapshot-validation-webhook"
          ];
          manifests.canal-config.content = {
            apiVersion = "helm.cattle.io/v1";
            kind = "HelmChartConfig";
            metadata = {
              name = "rke2-canal";
              namespace = "kube-system";
            };
            spec.valuesContent = builtins.toJSON { flannel.iface = "eth1"; };
          };
        };

        networking.firewall.enable = false;

        systemd.tmpfiles.rules = [
          "d /var/secrets 0700 root root - -"
          "f ${agentTokenFile} 0600 root root - ${agentTokenValue}"
        ];

        virtualisation = {
          cores = 4;
          memorySize = 4096;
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

    EDGE_KUBECONFIG = "/etc/rancher/rke2/rke2.yaml"
    NODE_A = "${nodeA}"
    NODE_B = "${nodeB}"
    LABEL = "node.longhorn.io/create-default-disk=true"

    # Explicit KUBECONFIG on every call; the driver shell's profile is not
    # something a test should be able to fail on, and a kubectl talking to the
    # wrong cluster would make every assertion below meaningless.
    def kubectl(cmd):
        return f"KUBECONFIG={EDGE_KUBECONFIG} kubectl {cmd}"

    start_all()

    edge.wait_for_unit("rke2-server.service")
    edge.wait_for_open_port(6443)

    # rke2-agent Requires losos-mesh-join, so waiting for the agent also proves
    # the stubbed join reported success and the seeded token was accepted.
    for m in (appliance_a, appliance_b):
        m.wait_for_unit("losos-mesh-join.service")
        m.wait_for_unit("rke2-agent.service")

    with subtest("both agents register in the same cluster"):
        edge.wait_until_succeeds(kubectl("get node " + NODE_A), timeout=900)
        edge.wait_until_succeeds(kubectl("get node " + NODE_B), timeout=900)
        items = json.loads(edge.succeed(kubectl("get nodes -o json")))["items"]
        by_name = {i["metadata"]["name"]: i for i in items}
        assert NODE_A in by_name and NODE_B in by_name, (
            f"the two agents did not register in one cluster; nodes are "
            f"{sorted(by_name)}"
        )
        assert by_name[NODE_A]["metadata"]["uid"] != by_name[NODE_B]["metadata"]["uid"], (
            "the two appliance names resolved to one node object"
        )
        print("mesh nodes:", sorted(by_name))

    with subtest("both contributing nodes carry the Longhorn disk label"):
        # The label is applied at registration by --node-label from
        # modules/cluster.nix; waiting on it also keeps the assertion from
        # racing the kubelet's first update of the node object.
        for name in (NODE_A, NODE_B):
            edge.wait_until_succeeds(
                kubectl(f"get node {name} --show-labels") + f" | grep -F {LABEL!r}",
                timeout=900,
            )
            labels = edge.succeed(kubectl(f"get node {name} --show-labels"))
            assert LABEL in labels, f"{name} registered without {LABEL}:\n{labels}"
            # The appliance label proves this came from cluster.nix's nodeLabel
            # list as a whole, not from some unrelated default label.
            ident = "losos-storage-a" if name == NODE_A else "losos-storage-b"
            assert f"losos.dev/appliance={ident}" in labels, (
                f"{name} lost its appliance label:\n{labels}"
            )
            print(name, "labels:", labels)

    with subtest("the two appliances can see each other over the mesh LAN"):
        # Each guest carries the OTHER appliance's eth1 address as a fixture;
        # pinging by that address proves the L3 path replica traffic would use.
        # The firewalls are off here — see the header for what that does and
        # does not prove. This is reachability, not replication.
        ip_of_b = appliance_a.succeed("cat /etc/losos-test-peer-ip").strip()
        ip_of_a = appliance_b.succeed("cat /etc/losos-test-peer-ip").strip()
        assert ip_of_a and ip_of_b and ip_of_a != ip_of_b, (
            f"peer fixtures are missing or identical: {ip_of_a!r}, {ip_of_b!r}"
        )
        appliance_a.wait_until_succeeds(f"ping -c 1 -W 2 {ip_of_b}", timeout=60)
        appliance_b.wait_until_succeeds(f"ping -c 1 -W 2 {ip_of_a}", timeout=60)

        # Tie the reachable address to the node the apiserver registered, so
        # "they can see each other" is about the two contributing nodes and
        # not about some other interface on the VMs.
        for name, peer_ip in ((NODE_A, ip_of_a), (NODE_B, ip_of_b)):
            node = json.loads(edge.succeed(kubectl(f"get node {name} -o json")))
            internal = [
                a["address"] for a in node["status"]["addresses"]
                if a["type"] == "InternalIP"
            ]
            print(name, "InternalIP:", internal)
            assert peer_ip in internal, (
                f"{name} registered InternalIPs {internal}, which do not include "
                f"the address the other appliance reached ({peer_ip})"
            )
  '';
}
