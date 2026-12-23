# The script of nix/tests/swarm-net.nix.
import json
import time

boxes = [a, b, c]
docker = "DOCKER_HOST=unix:///run/losos-docker/notshared/docker.sock docker"
unit = "losos-docker-notshared.service"
ip = {"a": "192.168.1.1", "b": "192.168.1.2", "c": "192.168.1.3"}


def api(node, method, path, body=None):
    token = "$(systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -)"
    sent = f"-H 'Content-Type: application/json' -d '{json.dumps(body)}'" if body is not None else ""
    out = node.succeed(
        f"curl -sS --fail-with-body --max-time 200 -X {method} {sent}"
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


def asked(node, command, times=6):
    """The tasks that answered, or nothing when a request failed."""
    code, out = node.execute(f"for i in $(seq {times}); do {command} || exit 1; done")
    return {line for line in out.splitlines() if line.startswith("salmon")} if code == 0 else set()


def published(node, where, times=6):
    return asked(node, f"curl -fsS --max-time 5 http://{where}:8080/", times)


def probe(node, command, name="probe"):
    found = f"$({docker} ps -q -f label=com.docker.swarm.service.name={name})"
    return f"{docker} exec {found} {command}"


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
    node.wait_until_succeeds(f"{docker} info >/dev/null", timeout=900)
    node.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")
    node.wait_for_open_port(8082)
    node.succeed(f"{docker} load < /etc/tiny.tar")

with subtest("lososd forms one Swarm whose overlays use the boxes' own keys"):
    api(a, "POST", "/api/swarm/init", {"advertiseAddr": ip["a"]})
    token = a.succeed(f"{docker} swarm join-token -q worker").strip()
    for node in [b, c]:
        api(node, "POST", "/api/swarm/join",
            {"manager": f"{ip['a']}:2377", "token": token, "advertiseAddr": ip[node.name]})
    until("three nodes", lambda: a.succeed(f"{docker} node ls").count("Ready") == 3)
    assert "encrypted" not in a.succeed(f"{docker} network inspect losos-mesh")
    a.succeed(f"{docker} network create -d overlay --attachable plain")
    a.succeed(f"{docker} network create -d overlay --opt encrypted sealed")
    a.succeed(
        f"{docker} service create --detach --no-resolve-image --name probe --mode global"
        " --network plain --network sealed tiny:1 sleep 1000000"
    )
    web()

with subtest("a published port answers on every box, from both tasks in turn"):
    until("both tasks from every box", lambda: everywhere(2), 900)
    for where in ip.values():
        assert len(published(c, where)) == 2, where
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
        seen = next(d for d in api(node, "GET", "/api/swarm/net")["daemons"] if d["account"] == "notshared")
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
    state = "/var/lib/losos-docker/notshared/data/swarm/docker-state.json"
    c.succeed(f"systemctl stop {unit}")
    c.succeed(f"jq '.DataPathAddr = \"\"' {state} > /tmp/s && cat /tmp/s > {state}")
    c.succeed(f"systemctl start {unit}")
    until("the box is back", lambda: len(published(c, ip["c"])) == 2, 900)
    c.succeed(f"test \"$(jq -r .DataPathAddr {state})\" = \"$(cat /run/losos-swarm-net/address)\"")
    until("the names are back", lambda: len(asked(c, probe(c, "wget -T 5 -qO- http://web:18080/"))) == 2)

with subtest("a box dies: the port goes on answering from the task that is left"):
    b.crash()
    boxes.remove(b)
    until("the living task alone", lambda: everywhere(1))
