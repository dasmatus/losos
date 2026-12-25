# The start of the Swarm tests' scripts (nix/tests/swarm-box.nix): three
# boxes pair with each other over hivemind and form one Swarm by themselves.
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

def address(node):
    return node.succeed("ip -4 -o addr show eth1 | awk '{print $4}' | cut -d/ -f1").strip()

def serving(node, ip):
    return node.execute(f"curl -fsS --max-time 5 http://{ip}:18080/")

# Only the boxes: a laptop starts once it is asked for something, and four
# machines at once are too slow to boot on a computer without KVM.
for node in boxes:
    node.start()
for node in boxes:
    node.wait_for_unit("losos-hivemind.service")
    node.wait_for_unit("losos-docker-mesh.service")
    node.wait_for_unit("lososd.service")

with subtest("the boxes pair over hivemind and trust each other's mesh keys"):
    keys = {}
    for node in boxes:
        # lososd answers once it has loaded its plugins, a while after its start.
        node.wait_until_succeeds("losos-ctl config")
        keys[node.name] = until(
            f"{node.name}'s mesh key",
            lambda: json.loads(node.succeed("losos-ctl config"))["mesh"].get("key"),
        )
    for shows, types in [(alpha, beta), (alpha, gamma), (beta, gamma)]:
        code = ask(shows, "pair-show")
        name = f"{shows.name}.local"
        assert ask(types, "pair-type", f"ws://{name}:2334", code) == name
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
        until("lososd's first Swarm pass", lambda: alpha.execute("journalctl -u lososd | grep -q 'swarm:'")[0] == 0)
        seen = until("three managers in one Swarm", formed, 1800)
    except AssertionError:
        told()
        raise
    print("docker node ls on alpha:", json.dumps(seen, indent=1))
    # Which box started the Swarm the others joined depends on timing;
    # every box ending in one Swarm is what counts.
    # On a slow machine Docker answers a join with a timeout and finishes it
    # in the background.
    told_joined = "swarm: .*(joined the Swarm at .* as a manager|Timeout was reached before node joined)"
    joined = [n.name for n in boxes if n.execute(f"journalctl -u lososd | grep -qE '{told_joined}'")[0] == 0]
    assert len(joined) == 2, joined
    ids = {n.succeed(f"{docker} info --format '{{{{.Swarm.Cluster.ID}}}}'").strip() for n in boxes}
    assert len(ids) == 1, ids

