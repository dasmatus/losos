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
    edge.wait_for_unit("losos-mesh-swarm.service")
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

with subtest("a box that lost its state joins again under its name"):
    old = ready_workers()[0]
    box.succeed(
        "systemctl stop losos-mesh-join losos-docker-mesh",
        "rm -rf /var/lib/losos-docker/mesh/data",
        "find / -xdev -name losos-mesh-join.args -delete",
        "systemctl start losos-docker-mesh losos-mesh-join",
    )

    def back(_last):
        workers = ready_workers()
        print(workers)
        return any(n["ID"] != old["ID"] and n["Hostname"] == old["Hostname"] for n in workers)

    retry(back, timeout_seconds=600)
