# The script of nix/tests/sharing-toggle.nix. `image` (the test image's
# tarball) is set by the Nix file.
import json
import time

boxes = [alpha, beta]
sock = "/run/losos-hivemind/control.sock"
docker = "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker"
state = "/var/lib/losos-docker/mesh/data"


def ask(node, *words):
    line = "\t".join(words)
    out = node.succeed(f"printf '%s\\n' '{line}' | socat -t 60 - UNIX-CONNECT:{sock}").strip()
    assert out == "ok" or out.startswith("ok\t"), f"{words[0]}: {out}"
    return out[3:]


def until(what, check, timeout=900):
    deadline = time.monotonic() + timeout
    while not (got := check()):
        if time.monotonic() > deadline:
            for node in boxes:
                print(node.name, node.execute("journalctl -u lososd -o cat | grep -i swarm | tail -20")[1])
                print(node.name, node.execute(f"{docker} node ls; systemctl --failed")[1])
            raise AssertionError(f"waited for {what}")
        time.sleep(5)
    return got


def seen(node):
    out = node.execute(f"{docker} node ls --format '{{{{json .}}}}'")[1]
    return [json.loads(line) for line in out.splitlines() if line.startswith("{")]


def managers(node):
    return sorted(n["Hostname"] for n in seen(node) if n["Status"] == "Ready" and n["ManagerStatus"])


def answers(node):
    return node.execute("curl -fsS --max-time 5 http://127.0.0.1:18080/")[0] == 0


def switch(node, on):
    path = systems[node.name] + ("" if on else "/specialisation/off")
    node.succeed(
        "mkdir -p /nix/var/nix/profiles",
        f"ln -sfn {path} /nix/var/nix/profiles/system",
        f"{path}/bin/switch-to-configuration test >&2",
        timeout=900,
    )


for node in boxes:
    node.start()

with subtest("the switch alone runs hivemind and the Swarm's daemon"):
    systems = {}
    for node in boxes:
        node.wait_for_unit("losos-hivemind.service")
        node.wait_until_succeeds("systemctl is-active losos-docker-mesh.service", 600)
        node.wait_for_unit("lososd.service")
        node.wait_for_unit("losos-volumes.service")
        systems[node.name] = node.succeed("readlink -f /run/booted-system").strip()

with subtest("paired, the boxes form one Swarm and both manage it"):
    code = ask(alpha, "pair-show")
    assert ask(beta, "pair-type", "ws://alpha.local:2334", code) == "alpha.local"
    until("two managers in one Swarm", lambda: managers(alpha) == ["alpha", "beta"], 1800)
    assert len(seen(alpha)) == 2, seen(alpha)

with subtest("a service of the Swarm runs"):
    for node in boxes:
        node.succeed(f"{docker} load < {image}")
    beta.succeed(
        f"{docker} service create --detach --no-resolve-image --name web"
        " --replicas 2 --replicas-max-per-node 1 --network host tiny:1"
    )
    for node in boxes:
        until(f"web on {node.name}", lambda: answers(node))

with subtest("switched off on one box, the other goes on alone"):
    switch(beta, on=False)
    beta.succeed("journalctl -o cat -u losos-swarm-drain | grep -q 'the other boxes go on without this one'")
    assert not answers(beta)
    beta.fail("systemctl is-active losos-hivemind.service")
    beta.fail("systemctl cat losos-volumes.service")
    beta.fail(f"test -s {state}/swarm/docker-state.json")
    beta.succeed("test -d /var/lib/losos-hivemind/objects || ls /var/lib/losos-hivemind")
    beta.succeed("systemctl is-active lososd.service")
    until("alpha the only manager", lambda: managers(alpha) == ["alpha"])
    assert answers(alpha), "the service stopped on the box that stayed"

with subtest("switched off on the last box, its Swarm is set aside"):
    switch(alpha, on=False)
    alpha.succeed("journalctl -o cat -u losos-swarm-drain | grep -q 'set aside with its services'")
    alpha.succeed(f"test -s {state}/swarm.old/docker-state.json")
    alpha.fail(f"test -e {state}/swarm/docker-state.json")
    time.sleep(30)
    assert not answers(alpha)
    # Nothing on the box brings it back by itself.
    alpha.succeed("systemctl restart lososd.service")
    time.sleep(60)
    alpha.fail(f"test -e {state}/swarm/docker-state.json")

with subtest("switched on again, the service is back and the other box joins"):
    switch(alpha, on=True)
    alpha.succeed("journalctl -o cat -u losos-swarm-move | grep -q 'is back with its services'")
    until("the service listed", lambda: "web" in alpha.execute(f"{docker} service ls --format '{{{{.Name}}}}'")[1])
    until("web on alpha", lambda: answers(alpha))
    switch(beta, on=True)
    until("two managers again", lambda: managers(alpha) == ["alpha", "beta"], 1800)
    until("web on beta", lambda: answers(beta))
    print(alpha.succeed(f"{docker} node ls; {docker} service ps web"))
