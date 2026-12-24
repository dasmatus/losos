# The script of nix/tests/swarm-net.nix.
import json
import time

boxes = [a, b, c]
docker = "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker"
unit = "losos-docker-mesh.service"
state = "/var/lib/losos-docker/mesh/data/swarm/docker-state.json"
named = "/run/losos-docker/mesh/rootlesskit/child_pid"
ip = {"a": "192.168.1.1", "b": "192.168.1.2", "c": "192.168.1.3"}


def api(node, method, path, body=None):
    token = "$(systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -)"
    sent = f"-H 'Content-Type: application/json' -d '{json.dumps(body)}'" if body is not None else ""
    out = node.succeed(
        f"curl -sS --fail-with-body --max-time 400 -X {method} {sent}"
        f' -H "Authorization: Bearer {token}" http://127.0.0.1:8082{path}'
    )
    return json.loads(out)


def until(what, check, timeout=400):
    deadline = time.monotonic() + timeout
    while True:
        got = check()
        if got:
            return got
        if time.monotonic() > deadline:
            told()
            raise AssertionError(f"waited for {what}")
        time.sleep(3)


def told():
    print(a.execute(f"{docker} service ps web --no-trunc; {docker} node ls")[1])
    for node in boxes:
        print(node.name, node.execute(
            "journalctl -b --no-pager -o cat -u 'losos-swarm-*' | tail -30;"
            "journalctl -b --no-pager -o cat -u lososd | grep -i swarmnet | tail;"
            f"journalctl -b --no-pager -o cat -u {unit} | grep -E 'level=(error|warn)' | tail -20;"
            "head /run/losos-swarm-net/plan/*/* /run/losos-swarm-net/seen/*/*"
        )[1])


def asked(node, command, times=20):
    """The tasks that answered, or nothing when a request failed."""
    code, out = node.execute(f"for i in $(seq {times}); do {command} || exit 1; done")
    return {line for line in out.splitlines() if line.startswith("salmon")} if code == 0 else set()


def published(node, where, times=20):
    return asked(node, f"curl -fsS --max-time 5 http://{where}:8080/", times)


def probe(node, command, name="probe"):
    found = f"$({docker} ps -q -f label=com.docker.swarm.service.name={name})"
    return f"{docker} exec {found} {command}"


def old(node, name):
    """Who answers at `name`, asked from the old service's task on this box."""
    return asked(node, probe(node, f"wget -T 5 -qO- http://{name}:18080/", "old"))


def web(extra=""):
    a.succeed(
        f"{docker} service create --detach --no-resolve-image --name web --network plain --network sealed"
        " --publish 8080:18080 --replicas 2 --replicas-max-per-node 1"
        f" --constraint node.hostname!=c {extra} tiny:1"
    )


def everywhere(count):
    return all(len(published(node, "127.0.0.1")) == count for node in boxes)


for node in boxes:
    node.start()
for node in boxes:
    node.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")
    node.wait_for_open_port(8082)
for node in [a, b]:
    node.wait_until_succeeds(f"{docker} info >/dev/null", timeout=900)
    node.succeed(f"{docker} load < /etc/tiny.tar")
key = f"curl -fsS --max-time 5 http://{ip['c']}:4790/"
c.fail(f"systemctl is-active {unit}")
a.fail(key)

with subtest("a Swarm from before the data path: its networks reach across boxes after a restart"):
    here = "--listen-addr 0.0.0.0:2377 --advertise-addr"
    a.succeed(f"{docker} swarm init {here} {ip['a']}")
    token = a.succeed(f"{docker} swarm join-token -q worker").strip()
    b.succeed(f"{docker} swarm join {here} {ip['b']} --token {token} {ip['a']}:2377")
    a.succeed(f"{docker} network create -d overlay --opt encrypted --attachable before")
    a.succeed(
        f"{docker} service create --detach --no-resolve-image --name old --mode global --network before tiny:1"
    )
    for node in [a, b]:
        until("its own task", lambda: old(node, "127.0.0.1"))
        assert not node.succeed(f"jq -r '.DataPathAddr // empty' {state}").strip()
    for node in [a, b]:
        node.succeed(f"systemctl restart {unit}")
    for node in [a, b]:
        until("both boxes' tasks on the old network", lambda: len(old(node, "old")) == 2, 900)
        node.succeed(f"test \"$(jq -r .DataPathAddr {state})\" = \"$(cat /run/losos-swarm-net/address)\"")
    for node in [b, a]:
        node.succeed(f"{docker} swarm leave --force")

with subtest("lososd forms one Swarm whose overlays use the boxes' own keys"):
    api(a, "POST", "/api/swarm/init", {"advertiseAddr": ip["a"]})
    token = a.succeed(f"{docker} swarm join-token -q worker").strip()
    for node in [b, c]:
        api(node, "POST", "/api/swarm/join",
            {"manager": f"{ip['a']}:2377", "token": token, "advertiseAddr": ip[node.name]})
    c.succeed(f"{docker} load < /etc/tiny.tar")
    a.wait_until_succeeds(key)
    until("three nodes", lambda: a.succeed(f"{docker} node ls").count("Ready") == 3)
    assert "encrypted" not in a.succeed(f"{docker} network inspect losos-mesh")
    a.succeed(f"{docker} network create -d overlay --attachable plain")
    a.succeed(f"{docker} network create -d overlay --opt encrypted sealed")
    a.succeed(
        f"{docker} service create --detach --no-resolve-image --name probe --mode global"
        " --network plain --network sealed tiny:1 sleep 1000000"
    )
    web()

with subtest("a published port answers on every box, from both tasks"):
    until("both tasks from every box", lambda: everywhere(2), 900)
    for where in ip.values():
        until("both from the LAN", lambda: len(published(b if where == ip["c"] else c, where)) == 2)
    assert not c.succeed(f"{docker} ps -q -f label=com.docker.swarm.service.name=web").strip()

with subtest("names: the service's address and its tasks', from a box with neither"):
    until("the service by name", lambda: len(asked(c, probe(c, "wget -T 5 -qO- http://web:18080/"))) == 2)
    vip = c.succeed(probe(c, "nslookup web 127.0.0.11 | awk '/^Address/ && !/:53/ {print $NF}'")).split()
    tasks = c.succeed(probe(c, "nslookup tasks.web 127.0.0.11 | awk '/^Address/ && !/:53/ {print $NF}'")).split()
    print("web is", vip, "and its tasks", tasks)
    assert len(set(tasks)) >= 2 and not set(vip) & set(tasks), (vip, tasks)

with subtest("nothing between the boxes is readable, and only Swarm's boxes are peers"):
    c.succeed("systemd-run --unit=wire tcpdump -i eth1 -w /tmp/wire -U")
    time.sleep(3)
    for _ in range(3):
        c.succeed(probe(c, "wget -T 5 -qO- http://web:18080/"))
    time.sleep(2)
    c.succeed("systemctl stop wire")
    assert c.succeed("tcpdump -nr /tmp/wire udp port 4790 2>/dev/null | head -3").strip()
    assert not c.succeed("tcpdump -nr /tmp/wire udp port 4789 2>/dev/null").strip()
    c.fail("grep -qa salmon /tmp/wire")
    for node in boxes:
        seen = next(d for d in api(node, "GET", "/api/swarm/net")["daemons"] if d["account"] == "mesh")
        print(node.name, json.dumps(seen))
        assert {box["at"] for box in seen["boxes"]} == set(ip.values()) - {ip[node.name]}, seen
        assert seen["waiting"] == [], seen

with subtest("large answers arrive whole over both kinds of overlay"):
    for network in ["plain", "sealed"]:
        task = a.succeed(
            f"{docker} inspect $({docker} ps -q -f label=com.docker.swarm.service.name=web)"
            f" --format '{{{{(index .NetworkSettings.Networks \"{network}\").IPAddress}}}}'"
        ).strip()
        got = c.succeed(probe(c, f"sh -c 'wget -T 60 -qO- http://{task}:18080/big | md5sum'")).strip()
        assert got == c.succeed(probe(c, f"wget -T 5 -qO- http://{task}:18080/sum")).strip(), network

with subtest("fewer tasks, then the service made again on the same port"):
    a.succeed(f"{docker} service scale --detach web=1")
    until("one task from every box", lambda: everywhere(1))
    a.succeed(f"{docker} service rm web")
    until("no answer", lambda: not published(b, ip["c"], 1))
    web("--env again=1")
    until("the new tasks from every box", lambda: everywhere(2))

with subtest("a daemon restarted, its Swarm older than its key, is back on the overlay"):
    # The path unit would start it again at once.
    c.succeed("systemctl stop losos-docker-mesh.path", f"systemctl stop {unit}")
    a.fail(key)
    c.succeed(f"jq '.DataPathAddr = \"\"' {state} > /tmp/s && cat /tmp/s > {state}")
    c.succeed("systemctl start losos-docker-mesh.path")
    until("the box is back", lambda: len(published(c, ip["c"])) == 2, 900)
    c.succeed(f"test \"$(jq -r .DataPathAddr {state})\" = \"$(cat /run/losos-swarm-net/address)\"")
    until("the names are back", lambda: len(asked(c, probe(c, "wget -T 5 -qO- http://web:18080/"))) == 2)

with subtest("root takes no namespace the daemon's user names: not the box's, not another process's"):
    c.succeed("systemd-run --unit=other -p PrivateNetwork=yes sleep 100000")
    other = c.succeed("systemctl show -P MainPID other").strip()
    true = c.succeed(f"cat {named}").strip()
    for told_pid in ["1", other]:
        c.succeed(f"echo {told_pid} > {named}", "systemctl restart losos-swarm-link")
        c.fail("ip link show losos-swarm")
        c.fail("ip -6 route show table all | grep -q losos-swarm")
        c.fail(f"nsenter -t {other} -n ip link show losos-swarm")
        c.succeed(f"nsenter -t {true} -n ip link show losos-swarm")
    c.succeed(f"echo {true} > {named}")
    until("the path is back", lambda: len(published(c, ip["c"])) == 2)

with subtest("a box dies: the port goes on answering from the task that is left"):
    b.crash()
    boxes.remove(b)
    until("the living task alone", lambda: everywhere(1))
