# The script of nix/tests/swarm-hivemind.nix, after swarm-boxes.py: the
# Swarm runs a service and loses a box. `image` (the test image's tarball)
# is set by the Nix file.
with subtest("a service replicated over the Swarm answers on every box"):
    for node in boxes:
        node.succeed(f"{docker} load < {image}")
    alpha.succeed(
        f"{docker} service create --detach --no-resolve-image --name web"
        " --replicas 3 --replicas-max-per-node 1 --network host tiny:1"
    )
    try:
        for node in boxes:
            ip = address(node)
            until(f"web on {node.name}", lambda: serving(alpha, ip)[0] == 0, 600)
    except AssertionError:
        print(alpha.execute(f"{docker} service ps web --no-trunc")[1])
        for node in boxes:
            print(node.name, node.execute("ss -ltnp; curl -sS --max-time 5 http://127.0.0.1:18080/")[1])
        raise
    print(alpha.succeed(f"{docker} service ps web"))

def node_says(node, field):
    return alpha.succeed(f"{docker} node inspect {node.name} --format '{{{{{field}}}}}'").strip()

def running_on():
    return alpha.succeed(f"{docker} service ps web -f desired-state=running --format '{{{{.Node}}}}'").split()

with subtest("managers label every box's node from its offer"):
    for node in boxes:
        until(f"{node.name}'s labels", lambda: node_says(node, 'index .Spec.Labels "losos.box"') == node.name)
        assert node_says(node, 'index .Spec.Labels "losos.kvm"') == "false"
        assert node_says(node, 'index .Spec.Labels "losos.sharing"') in ("true", "false")
        assert node_says(node, 'index .Description.Engine.Labels "losos.node"') != ""

with subtest("a box going down is drained first, and comes back active"):
    alpha.succeed(f"{docker} service scale --detach web=1")
    until("one task", lambda: len(running_on()) == 1)
    where = next(n for n in boxes if n.name == running_on()[0])
    # Stopping the unit is what a shutdown does; it waits for the drain.
    where.succeed("systemctl stop losos-swarm-drain")
    where.succeed("journalctl -u losos-swarm-drain | grep -q 'drained: the mesh moved'")
    assert node_says(where, ".Spec.Availability") == "drain"
    until("the task off the drained box", lambda: running_on() and running_on()[0] != where.name)
    where.succeed("systemctl start losos-swarm-drain")
    until(f"{where.name} active again", lambda: node_says(where, ".Spec.Availability") == "active")

with subtest("a box switched off: the Swarm moves its task and keeps answering"):
    task = alpha.succeed(f"{docker} service ps web -f desired-state=running --format '{{{{.Node}}}}'").strip()
    victim = next(n for n in boxes if n.name == task)
    keep = [n for n in boxes if n is not victim]
    print(f"web runs on {task}; switching it off")
    victim.crash()
    def moved():
        # The dead box may have been the Raft leader: the managers answer
        # DeadlineExceeded until they elect another, so a failure is a "not yet".
        code, out = keep[0].execute(
            f"{docker} service ps web -f desired-state=running --format '{{{{.Node}}}} {{{{.CurrentState}}}}'"
        )
        out = out.split() if code == 0 else []
        return out and out[0] != task and out[1] == "Running" and out[0]
    now = until("the task on a living box", moved)
    host = next(n for n in keep if n.name == now)
    ip = address(host)
    until(f"web on {now}", lambda: serving(keep[0], ip)[0] == 0)
    print(keep[0].succeed(f"{docker} node ls"))
    print(keep[0].succeed(f"{docker} service ps web"))
