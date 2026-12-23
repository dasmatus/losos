# The script of nix/tests/swarm-hivemind.nix: three boxes pair over
# hivemind, form one Swarm by themselves, run a service, and lose a box.
# `image` (the test image's tarball) is set by the Nix file.
import json
import time

boxes = [alpha, beta, gamma]
sock = "/run/losos-hivemind/control.sock"
docker = "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker"

def ask(node, *words):
    line = "\t".join(words)
    out = node.succeed(f"printf '%s\\n' '{line}' | socat -t 60 - UNIX-CONNECT:{sock}").strip()
    assert out == "ok" or out.startswith("ok\t"), f"{words[0]}: {out}"
    return out[3:]

def until(what, check, timeout=900):
    deadline = time.monotonic() + timeout
    while True:
        got = check()
        if got:
            return got
        assert time.monotonic() < deadline, f"waited for {what}"
        time.sleep(10)

def nodes_seen(node):
    out = node.succeed(f"{docker} node ls --format '{{{{json .}}}}' || true")
    return [json.loads(l) for l in out.splitlines() if l.strip()]

def serving(node, ip):
    return node.execute(f"curl -fsS --max-time 5 http://{ip}:18080/")

start_all()
for node in boxes:
    node.wait_for_unit("losos-hivemind.service")
    node.wait_for_unit("losos-docker-mesh.service")
    node.wait_for_unit("lososd.service")

with subtest("the boxes pair over hivemind and trust each other's mesh keys"):
    keys = {}
    for node in boxes:
        keys[node.name] = until(
            f"{node.name}'s mesh key",
            lambda: json.loads(node.succeed("losos-ctl config"))["mesh"].get("key"),
        )
    for other in [beta, gamma]:
        code = ask(alpha, "pair-show")
        assert ask(other, "pair-type", "ws://alpha.local:2334", code) == "alpha.local"
    trusted = " ".join(keys.values())
    for node in boxes:
        node.succeed(
            "mkdir -p /run/systemd/system/lososd.service.d && printf '[Service]\\n"
            f"Environment=\"LOSOS_MESH_TRUSTED_KEYS={trusted}\"\\n'"
            " > /run/systemd/system/lososd.service.d/keys.conf"
            " && systemctl daemon-reload && systemctl restart lososd"
        )

with subtest("they form one Swarm by themselves, with three managers"):
    def formed():
        seen = nodes_seen(alpha)
        ready = [n for n in seen if n["Status"] == "Ready"]
        return len(ready) == 3 and all(n["ManagerStatus"] for n in ready) and seen
    def told():
        for node in boxes:
            print(node.name, node.execute("journalctl -u lososd -o cat | grep -i -e swarm -e hivemind | tail -20")[1])
            print(node.name, node.execute("journalctl -u losos-hivemind -o cat | tail -15")[1])
            print(node.name, node.execute(f"{docker} node ls")[1])
    try:
        until("lososd's first Swarm pass", lambda: alpha.execute("journalctl -u lososd | grep -q 'swarm:'")[0] == 0, 180)
        seen = until("three managers in one Swarm", formed, 600)
    except AssertionError:
        told()
        raise
    print("docker node ls on alpha:", json.dumps(seen, indent=1))
    # Which box started the Swarm the others joined depends on timing;
    # every box ending in one Swarm is what counts.
    joined = [
        n.name for n in boxes
        if n.execute("journalctl -u lososd | grep -q 'swarm: .*joined the Swarm at .* as a manager'")[0] == 0
    ]
    assert len(joined) == 2, joined
    ids = {n.succeed(f"{docker} info --format '{{{{.Swarm.Cluster.ID}}}}'").strip() for n in boxes}
    assert len(ids) == 1, ids

with subtest("a box left a worker beside its dead manager entry is promoted"):
    gamma.succeed("systemctl stop lososd")
    old = gamma.succeed(f"{docker} info --format '{{{{.Swarm.NodeID}}}}'").strip()
    # What a join that failed half way leaves: a dead manager entry, and the
    # box back under a new id as a worker.
    gamma.succeed(f"{docker} swarm leave --force")
    token = alpha.succeed(f"{docker} swarm join-token -q worker").strip()
    alpha_ip, gamma_ip = (
        n.succeed("ip -4 -o addr show eth1 | awk '{print $4}' | cut -d/ -f1").strip() for n in (alpha, gamma)
    )
    gamma.succeed(
        f"{docker} swarm join --token {token} --listen-addr 0.0.0.0:2377 --advertise-addr {gamma_ip}"
        f" $(sed 's/^/--data-path-addr /' /run/losos-swarm-net/address 2>/dev/null) {alpha_ip}:2377"
    )
    new = gamma.succeed(f"{docker} info --format '{{{{.Swarm.NodeID}}}}'").strip()
    def entry(node_id):
        return next((n for n in nodes_seen(alpha) if n["ID"] == node_id), None)
    until("gamma ready under its new id", lambda: (entry(new) or {}).get("Status") == "Ready")
    print(alpha.succeed(f"{docker} node ls"))
    # Its box has not offered this node yet, so no manager promotes it.
    time.sleep(60)
    assert new != old and entry(new)["ManagerStatus"] == "", entry(new)
    gamma.succeed("systemctl start lososd")
    until("gamma a manager again", lambda: (entry(new) or {}).get("ManagerStatus") == "Reachable", 300)
    until("the dead entry gone", lambda: entry(old) is None, 300)
    print(alpha.succeed(f"{docker} node ls"))
    journals = [n.execute("journalctl -u lososd -o cat | grep 'promoted gamma to a manager'") for n in [alpha, beta]]
    print(journals)
    assert any(code == 0 for code, _ in journals), journals

with subtest("a service replicated over the Swarm answers on every box"):
    for node in boxes:
        node.succeed(f"{docker} load < {image}")
    alpha.succeed(
        f"{docker} service create --detach --no-resolve-image --name web"
        " --replicas 3 --replicas-max-per-node 1 --network host tiny:1"
    )
    try:
        for node in boxes:
            ip = node.succeed("ip -4 -o addr show eth1 | awk '{print $4}' | cut -d/ -f1").strip()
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

with subtest("a box whose Swarm key is gone joins again by itself"):
    for node in boxes:
        node.succeed("test -s /etc/credstore.encrypted/swarm-unlock-key")
    old = gamma.succeed(f"{docker} info --format '{{{{.Swarm.NodeID}}}}'").strip()
    gamma.succeed(
        "systemctl stop lososd",
        "rm /etc/credstore.encrypted/swarm-unlock-key",
        "systemctl restart losos-docker-mesh",
    )
    gamma.wait_until_succeeds(f"{docker} info --format '{{{{.Swarm.LocalNodeState}}}}' | grep -qx locked", 300)
    gamma.succeed("systemctl start lososd")
    until("gamma under a new node id", lambda: formed() and gamma.succeed(
        f"{docker} info --format '{{{{.Swarm.NodeID}}}}'").strip() not in ("", old))
    gamma.succeed("journalctl -u lososd | grep -q 'no key on this box opens its Swarm'")
    # Its first join is often refused, before its port is open to the others;
    # the managers clear that nameless entry after five minutes.
    until("only living entries", lambda: len(nodes_seen(alpha)) == 3)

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
    ip = host.succeed("ip -4 -o addr show eth1 | awk '{print $4}' | cut -d/ -f1").strip()
    until(f"web on {now}", lambda: serving(keep[0], ip)[0] == 0)
    print(keep[0].succeed(f"{docker} node ls"))
    print(keep[0].succeed(f"{docker} service ps web"))
