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

with subtest("a box switched off: the Swarm moves its task and keeps answering"):
    alpha.succeed(f"{docker} service scale --detach web=1")
    until("one task", lambda: len(alpha.succeed(f"{docker} service ps web -q -f desired-state=running").split()) == 1)
    task = alpha.succeed(f"{docker} service ps web -f desired-state=running --format '{{{{.Node}}}}'").strip()
    victim = next(n for n in boxes if n.name == task)
    keep = [n for n in boxes if n is not victim]
    print(f"web runs on {task}; switching it off")
    victim.crash()
    def moved():
        out = keep[0].succeed(
            f"{docker} service ps web -f desired-state=running --format '{{{{.Node}}}} {{{{.CurrentState}}}}'"
        ).split()
        return out and out[0] != task and out[1] == "Running" and out[0]
    now = until("the task on a living box", moved)
    host = next(n for n in keep if n.name == now)
    ip = address(host)
    until(f"web on {now}", lambda: serving(keep[0], ip)[0] == 0)
    print(keep[0].succeed(f"{docker} node ls"))
    print(keep[0].succeed(f"{docker} service ps web"))
