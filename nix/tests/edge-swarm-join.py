# The script of nix/tests/edge-swarm-join.nix: a box joins an edge's Swarm,
# runs a service, loses its state and joins again. `image` (the test image's
# tarball) is set by the Nix file.
import json

docker = "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker"


def seen():
    out = edge.succeed(f"{docker} node ls --format '{{{{json .}}}}'")
    return [json.loads(line) for line in out.splitlines() if line.strip()]


def ready_workers():
    return [n for n in seen() if n["Status"] == "Ready" and not n["ManagerStatus"]]


def joined(_last):
    workers = ready_workers()
    print(workers, box.execute("journalctl -u losos-mesh-join -o cat | tail -n 5")[1])
    return len(workers) == 1


start_all()

with subtest("the edge runs a Swarm and holds its worker token"):
    edge.wait_for_unit("losos-registrar.service")
    # Not wait_for_unit: Docker can miss its first start on a slow machine, and
    # its restart then takes this unit through "failed" before it runs again.
    edge.wait_until_succeeds("systemctl is-active losos-mesh-swarm.service", 600)
    edge.succeed(f"{docker} info --format '{{{{.Swarm.LocalNodeState}}}}' | grep -qx active")

with subtest("the box joins by itself, as a worker"):
    retry(joined, timeout_seconds=600)
    box.wait_for_unit("losos-mesh-join.service")

with subtest("the edge knows which node the box is, from the box itself"):
    node = ready_workers()[0]["ID"]
    windows = "/var/lib/losos-registrar/registry.json"
    edge.wait_until_succeeds(f"grep -q {node} {windows} || {{ ls {windows}; false; }}", 60)

with subtest("a service on the workers runs on the box and answers"):
    box.succeed(f"{docker} load -i {image}")
    edge.succeed(
        f"{docker} service create --detach --no-resolve-image --name tiny"
        " --constraint node.role==worker --network host tiny:1"
    )
    box.wait_until_succeeds("curl -fsS http://127.0.0.1:18080/ | grep -qx from-the-box", 300)

with subtest("the edge's Swarm locks at rest and is opened after a restart"):
    edge.succeed(f"{docker} info --format '{{{{json .Swarm.Cluster.Spec}}}}' | grep -q '\"AutoLockManagers\":true'")
    edge.succeed("systemctl kill -s KILL losos-docker-mesh")
    edge.wait_until_succeeds("journalctl -o cat | grep -qx 'unlocked the Swarm after a restart'", 400)
    edge.wait_until_succeeds(f"{docker} service ls --format '{{{{.Name}}}}' | grep -qx tiny", 300)
    retry(joined, timeout_seconds=600)

with subtest("an edge that could not seal the key tries again"):
    edge.succeed("systemctl stop losos-mesh-window.timer")
    sealed = "/var/lib/losos-mesh/swarm-unlock-key.cred"
    lock = f"{docker} info --format '{{{{.Swarm.Cluster.Spec.EncryptionConfig.AutoLockManagers}}}}'"
    # A folder where the sealed key is written first: nothing can be saved.
    edge.succeed(f"{docker} swarm update --autolock=false", f"rm {sealed}", f"mkdir {sealed}.new")
    edge.succeed("systemctl start losos-mesh-window")
    assert edge.succeed(lock).strip() == "false"
    edge.succeed(f"rmdir {sealed}.new", "systemctl start losos-mesh-window")
    assert edge.succeed(lock).strip() == "true"
    edge.succeed(f"test -s {sealed}")
    # Locked, but the saved key is gone and cannot be saved again: unlocked,
    # so that a restart does not lose the Swarm.
    edge.succeed(f"rm {sealed}", f"mkdir {sealed}.new", "systemctl start losos-mesh-window")
    assert edge.succeed(lock).strip() == "false"
    edge.succeed(f"rmdir {sealed}.new", "systemctl start losos-mesh-window")
    assert edge.succeed(lock).strip() == "true"
    edge.succeed(f"test -s {sealed}", "systemctl start losos-mesh-window.timer")

with subtest("a box is open only while the edge's file says so"):
    # The registrar writes the file; here the test does.
    edge.succeed("systemctl stop losos-mesh-window.timer losos-registrar")
    windows = "/var/lib/losos-registrar/compute-windows.json"
    row = {"node_name": "riverbox", "share_compute": True, "idle": True, "tz": "Europe/Berlin"}
    day = {"window_start": "00:00", "window_end": "23:59"}

    def label(content):
        """The box's label once the edge has read `content` (None: no file)."""
        if content is None:
            edge.succeed(f"rm {windows}")
        else:
            edge.succeed(f"cat > {windows} <<'END'\n{content}\nEND")
        edge.succeed("systemctl start losos-mesh-window")
        node = ready_workers()[0]["ID"]
        return edge.succeed(
            f"{docker} node inspect {node} --format '{{{{index .Spec.Labels \"losos.window\"}}}}'"
        ).strip()

    opened = json.dumps({"nodes": [row | day]})
    for shut in [
        json.dumps({"nodes": []}),
        json.dumps({"nodes": [row]}),
        json.dumps({"nodes": [row | day | {"idle": False}]}),
        "not JSON",
        None,
    ]:
        assert label(opened) == "open"
        assert label(shut) == "closed", shut
    edge.succeed("systemctl start losos-registrar losos-mesh-window.timer")

with subtest("a box that lost its state joins again under its name"):
    old = ready_workers()[0]
    box.succeed(
        "systemctl stop losos-mesh-join losos-docker-mesh",
        "rm -rf /var/lib/losos-docker/mesh/data",
        "find / -xdev -name losos-mesh-join.args -delete",
        "systemctl start --no-block losos-docker-mesh losos-mesh-join",
    )

    def back(_last):
        workers = ready_workers()
        print(workers)
        return any(n["ID"] != old["ID"] and n["Hostname"] == old["Hostname"] for n in workers)

    retry(back, timeout_seconds=600)
