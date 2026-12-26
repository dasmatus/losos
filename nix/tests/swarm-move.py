# The script of nix/tests/swarm-move.nix. `image` is set by the Nix file.
def docker(account, command):
    return box.succeed(f"DOCKER_HOST=unix:///run/losos-docker/{account}/docker.sock docker {command}").strip()


def up(account):
    box.wait_until_succeeds(
        f"DOCKER_HOST=unix:///run/losos-docker/{account}/docker.sock docker info", timeout=600
    )


def swarm(account):
    return docker(account, "info --format '{{.Swarm.LocalNodeState}} {{with .Swarm.Cluster}}{{.ID}}{{end}}'")


def forget_the_mesh():
    """Back to the box before the move: docker-mesh is in no Swarm."""
    box.succeed(
        "systemctl stop losos-docker-mesh losos-swarm-move",
        "rm -rf /var/lib/losos-docker/mesh/data/swarm/*",
    )


def upgrade():
    box.succeed("systemctl start losos-docker-mesh")
    up("mesh")
    up("notshared")


start_all()
box.wait_for_unit("multi-user.target")
ip = box.succeed("ip -4 -o addr show eth1 | awk '{print $4}' | cut -d/ -f1").split()[0]
for account in ["mesh", "notshared"]:
    up(account)
    docker(account, f"load -i {image}")

with subtest("the mesh's Swarm moves with its id, its token and its service"):
    forget_the_mesh()
    docker("notshared", f"swarm init --listen-addr 0.0.0.0:2377 --advertise-addr {ip}")
    docker("notshared", "service create --detach --no-resolve-image --name tiny --network host tiny:1")
    before = swarm("notshared")
    token = docker("notshared", "swarm join-token -q worker")
    assert before.startswith("active "), before
    upgrade()
    assert swarm("mesh") == before, swarm("mesh")
    assert docker("mesh", "swarm join-token -q worker") == token
    assert swarm("notshared") == "inactive", swarm("notshared")
    box.wait_until_succeeds(
        "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker ps --format '{{.Names}}' | grep -q '^tiny'",
        timeout=300,
    )

with subtest("the owner's Docker and what needs it are up again"):
    box.wait_until_succeeds("systemctl is-active losos-docker-notshared rides-along", timeout=120)

with subtest("a Swarm of the owner's Docker alone stays where it is"):
    forget_the_mesh()
    docker("notshared", "swarm init --listen-addr 127.0.0.1:2399 --advertise-addr 127.0.0.1")
    own = swarm("notshared")
    upgrade()
    assert swarm("notshared") == own
    assert swarm("mesh") == "inactive", swarm("mesh")
    docker("notshared", "swarm leave --force")

with subtest("a docker-mesh that is in a Swarm keeps it, and the old one goes aside"):
    docker("mesh", f"swarm init --listen-addr 0.0.0.0:2377 --advertise-addr {ip}")
    kept = swarm("mesh")
    box.succeed("systemctl stop losos-docker-mesh losos-swarm-move")
    docker("notshared", f"swarm init --listen-addr 0.0.0.0:2377 --advertise-addr {ip}")
    upgrade()
    assert swarm("mesh") == kept, swarm("mesh")
    assert swarm("notshared") == "inactive", swarm("notshared")

with subtest("a box that left the mesh frees the owner's Docker for its apps"):
    # docker-mesh is still running in the mesh's Swarm, as on a real box.
    box.succeed("systemctl stop losos-swarm-move")
    docker("notshared", f"swarm init --listen-addr 0.0.0.0:2378 --advertise-addr {ip}:2378")
    box.succeed("/run/booted-system/specialisation/left/bin/switch-to-configuration test >&2")
    box.succeed("test -s /var/lib/losos-docker/mesh/data/swarm.old/docker-state.json")
    box.fail("test -e /var/lib/losos-docker/mesh/data/swarm/docker-state.json")
    up("notshared")
    assert swarm("notshared") == "inactive", swarm("notshared")
    box.fail("systemctl is-active losos-docker-mesh")
    docker("notshared", "swarm init --listen-addr 127.0.0.1:2471 --advertise-addr 127.0.0.1:2471")
    box.wait_until_succeeds("systemctl is-active losos-docker-notshared rides-along", timeout=120)

with subtest("off the mesh, a Swarm the LAN's buttons made comes back at boot, any other not"):
    box.succeed("mkdir -p /var/lib/losos && touch /var/lib/losos/swarm-lan")
    box.succeed("systemctl start losos-docker-mesh")
    up("mesh")
    docker("mesh", f"swarm init --listen-addr 0.0.0.0:2377 --advertise-addr {ip}")
    lan = swarm("mesh")
    # As at boot: the move runs first, then the path unit starts the daemon.
    box.succeed("systemctl stop losos-docker-mesh.path losos-docker-mesh")
    box.succeed("systemctl restart losos-swarm-move && systemctl start losos-docker-mesh.path")
    box.wait_until_succeeds("systemctl is-active losos-docker-mesh", timeout=120)
    up("mesh")
    assert swarm("mesh") == lan, swarm("mesh")
    box.succeed("rm /var/lib/losos/swarm-lan")
    box.succeed("systemctl stop losos-docker-mesh.path losos-docker-mesh")
    box.succeed("systemctl restart losos-swarm-move && systemctl start losos-docker-mesh.path")
    box.sleep(10)
    box.fail("systemctl is-active losos-docker-mesh")
    box.fail("test -e /var/lib/losos-docker/mesh/data/swarm/docker-state.json")
    # A link that docker-mesh could plant does not lead root elsewhere.
    box.succeed("mkdir -p /root/elsewhere/swarm && echo {} > /root/elsewhere/swarm/docker-state.json")
    box.succeed("mv /var/lib/losos-docker/mesh/data /var/lib/losos-docker/mesh/data.real")
    box.succeed("ln -s /root/elsewhere /var/lib/losos-docker/mesh/data")
    box.succeed("systemctl restart losos-swarm-move && systemctl start losos-docker-mesh.path")
    box.succeed("test -e /root/elsewhere/swarm/docker-state.json")
    box.fail("test -e /root/elsewhere/swarm.old")
    # The link is gone, so the path unit has nothing to start the daemon on.
    box.fail("test -L /var/lib/losos-docker/mesh/data")
    box.sleep(10)
    box.fail("systemctl is-active losos-docker-mesh")
    box.succeed("rm -rf /var/lib/losos-docker/mesh/data && mv /var/lib/losos-docker/mesh/data.real /var/lib/losos-docker/mesh/data")
