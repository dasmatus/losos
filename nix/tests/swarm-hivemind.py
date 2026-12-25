# The script of nix/tests/swarm-hivemind.nix, after swarm-boxes.py: the
# Swarm mends itself after a failed join, runs a service and loses a box. `image` (the test image's tarball)
# is set by the Nix file.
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
    # The managers cannot dial it back at first. Docker stops its Swarm then,
    # and with the lock on it stays stopped until lososd restarts the daemon.
    shut = "INPUT -p tcp --dport 2377 -j REJECT --reject-with tcp-reset"
    gamma.succeed(f"iptables -I {shut}", "systemctl start lososd")
    gamma.wait_until_succeeds("journalctl -u lososd | grep -q 'restarting docker-mesh'", 300)
    gamma.succeed(f"iptables -D {shut}")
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

with subtest("a box whose join Docker gave up on joins again by itself"):
    gamma.succeed("systemctl stop lososd", f"{docker} swarm leave --force")
    until("gamma seen down", lambda: any(n["Hostname"] == "gamma" and n["Status"] != "Ready" for n in nodes_seen(alpha)))
    # Two passes of the managers, so that their offers count one manager
    # less: gamma then joins as a manager, the join this is about.
    time.sleep(50)
    # Nothing gets out, so the join outlasts Docker's 20 seconds; then the
    # managers cannot dial back, so Docker's own go in the background fails.
    ways = {"out": "OUTPUT -o eth1 -p tcp --dport 2377 -j DROP", "in": "INPUT -i eth1 -p tcp --dport 2377 -j DROP"}
    gamma.succeed(*(f"iptables -I {way}" for way in ways.values()))
    gamma.succeed("systemctl start lososd")
    gamma.wait_until_succeeds("journalctl -u lososd | grep -q 'Timeout was reached before node joined'", 300)
    gamma.succeed(f"iptables -D {ways['out']}")
    gamma.wait_until_succeeds(f"{docker} info --format '{{{{.Swarm.LocalNodeState}}}}' | grep -qx error", 300)
    gamma.succeed(f"iptables -D {ways['in']}")
    gamma.wait_until_succeeds("journalctl -u lososd | grep -q 'not in the Swarm yet, Docker says error'", 300)
    gamma.wait_until_succeeds("journalctl -u lososd | grep -q 'Docker gave up on the join; joining again'", 600)
    until("three managers again", lambda: formed() and len(nodes_seen(alpha)) == 3)

with subtest("a box whose Docker hangs while it leaves its Swarm comes back by itself"):
    # Docker can hang when a network is read while it leaves (leave.rs); ask
    # all the time, so that it is likely to. Hung or not, gamma ends up in.
    restarts = "journalctl -u lososd -o cat | grep -c 'restarting docker-mesh'"
    before = gamma.execute(restarts)[1].strip()
    mesh = gamma.succeed(f"{docker} network inspect losos-mesh --format '{{{{.Id}}}}'").strip()
    asks = f"http://docker/networks/{mesh}?ask=[1-1000000]"
    gamma.succeed(
        "for n in 1 2 3 4; do systemd-run --quiet --unit=ask-$n"
        f" $(command -v curl) -s -o /dev/null --unix-socket /run/losos-docker/mesh/docker.sock '{asks}'; done"
    )
    token = "$(systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -)"
    print(gamma.execute(
        f"curl -sS --max-time 180 -X POST -H \"Authorization: Bearer {token}\""
        " http://127.0.0.1:8082/api/swarm/leave"
    )[1])
    gamma.execute("systemctl stop 'ask-*'")
    print("hung:", gamma.execute(restarts)[1].strip() != before)
    gamma.wait_until_succeeds(f"{docker} info --format '{{{{.Swarm.ControlAvailable}}}}' | grep -qx true", 900)
    # The entry it left counts as a manager until it is cleared.
    until("three managers again", lambda: formed() and len(nodes_seen(alpha)) == 3)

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
