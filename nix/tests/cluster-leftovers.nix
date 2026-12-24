# A box that ran the local k3s of an older build, after the update.
#
# modules/cluster.nix no longer runs a Kubernetes of any kind. What such a
# box still has on disk is the old cluster's state, and this test checks
# what happens to it, on one VM with the real module and mesh storage on
# (the setting that used to start k3s):
#
#   1. no k3s and no system containerd is part of the system, and the mesh
#      join is wired to the rootless Docker daemon;
#   2. on the next boot the old cluster's folders are gone;
#   3. the apps' own files, in the data domains, are left alone, and so is
#      rootless Docker's state;
#   4. every app that came from a chart is marked as stopped;
#   5. a rebuild on the running box (systemd-tmpfiles without --boot) does
#      not touch the folders, because the old pods' mounts may still be there.
#
# The join itself is nix/tests/mesh-storage.nix's.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
in

pkgs.testers.nixosTest {
  name = "losos-cluster-leftovers";

  nodes.box =
    { lib, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/cluster.nix
      ];

      losos = {
        edgeGateway = {
          tunnel.enable = true;
          applianceId = "losos-test-appliance";
          tokenFile = "/var/secrets/losos-proxy-token";
          registrar.package = lososPkgs.losos-registrar;
        };
        cluster.enable = true;
        # An older overrides.nix may still say these.
        cluster.kubeletPort = 10260;
        cluster.k3s.package = null;
        sharingMyStorage = true;
      };

      # No Docker daemon and no edge here: the join has nothing to dial.
      systemd.services.losos-mesh-join.wantedBy = lib.mkForce [ ];
    };

  testScript = ''
    import json

    old = [
        "/var/lib/rancher/k3s",
        "/var/lib/containerd",
        "/var/lib/losos/k3s-static-pods",
        "/persist/etc/rancher",
    ]
    kept = [
        "/home/shared/data/apps/notes",
        "/var/lib/losos-docker/shared/data",
        "/var/lib/losos/apps",
    ]

    box.wait_for_unit("multi-user.target")

    with subtest("no Kubernetes in the system"):
        for unit in ("k3s", "rke2-agent", "rke2-server", "containerd", "losos-workload-images"):
            box.fail(f"systemctl cat {unit}.service")
        join = box.succeed("systemctl show -p Environment,Requires losos-mesh-join")
        assert "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock" in join, join
        assert "losos-docker-mesh.service" in join, join

    for folder in old + kept:
        box.succeed(f"mkdir -p {folder}/deep && echo here > {folder}/deep/marker")

    apps = {
        "board": {"runAs": "shared", "phase": "running"},
        "wiki": {"runAs": "shared", "phase": "running", "kind": "chart"},
        "photos": {"runAs": "notshared", "phase": "running", "kind": "chart"},
        "notes": {"runAs": "shared", "phase": "running", "kind": "compose"},
    }
    for name, record in apps.items():
        folder = f"/var/lib/losos/apps/{name}"
        box.succeed(f"mkdir -p {folder}; echo '{json.dumps(record)}' > {folder}/app.json")

    with subtest("a rebuild on the running box leaves the old folders"):
        box.succeed("systemd-tmpfiles --create --remove")
        for folder in old + kept:
            box.succeed(f"test -e {folder}/deep/marker")

    with subtest("the next boot clears the old cluster and nothing else"):
        box.shutdown()
        box.start()
        box.wait_for_unit("multi-user.target")
        for folder in old:
            box.fail(f"test -e {folder}")
        for folder in kept:
            box.succeed(f"grep -qx here {folder}/deep/marker")

    with subtest("only the apps that came from a chart are marked as stopped"):
        box.wait_for_unit("losos-cluster-leftovers.service")
        phases = {
            name: json.loads(box.succeed(f"cat /var/lib/losos/apps/{name}/app.json"))["phase"]
            for name in apps
        }
        assert phases == {
            "board": "failed", "wiki": "failed", "photos": "failed", "notes": "running"
        }, phases
  '';
}
