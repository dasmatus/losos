# The script of nix/tests/docker-ports.nix.
boxes = [a, b]
ip = {"a": "192.168.1.1", "b": "192.168.1.2"}
chain = "iptables -w -S losos-docker-ports"


def at(account):
    return f"DOCKER_HOST=unix:///run/losos-docker/{account}/docker.sock docker"


def answers(box, port, extra=""):
    return f"curl -fsS --max-time 5 {extra} http://{ip[box.name]}:{port}/ | grep -q salmon"


def told(box):
    print(box.name, box.execute(
        f"{chain}; ss -ltnup; journalctl -b --no-pager -o cat -u 'losos-docker-ports*' | tail -40;"
        "journalctl -b --no-pager -o cat -u 'losos-docker-*' | grep -iE 'plugin|level=(warn|error)' | tail -40;"
        "journalctl -b --no-pager | grep -i 'apparmor=.DENIED' | tail -20"
    )[1])


def opens(box, port, timeout=120):
    try:
        laptop.wait_until_succeeds(answers(box, port), timeout=timeout)
    except Exception:
        told(box)
        raise


def closes(box, port, timeout=60):
    box.wait_until_fails(f"{chain} | grep -q -- '--dport {port} '", timeout=timeout)
    laptop.fail(answers(box, port))


def ready(box, *accounts):
    """Each account's Docker runs the plugin, in its profile."""
    for account in accounts:
        # In turn: containerd has 15 seconds to start, too few for two at once.
        box.succeed(f"systemctl start losos-docker-{account}")
        try:
            box.wait_until_succeeds(
                f"systemctl is-active losos-docker-ports-plugin-{account}", timeout=1500
            )
        except Exception:
            told(box)
            raise
        shown = box.succeed(f"{at(account)} plugin ls --format '{{{{.Name}}}} {{{{.Enabled}}}}'")
        assert shown.startswith("losos/ports:") and shown.strip().endswith("true"), shown
        box.succeed(f"{at(account)} load < /etc/tiny.tar")
    profiles = box.succeed("cat $(printf '/proc/%s/attr/current ' $(pgrep -f '^/losos-docker-ports plugin'))")
    assert profiles.splitlines() == ["losos-docker-plugin (enforce)"] * len(accounts), profiles
    assert "-A" not in box.succeed(chain)


# The second box starts once it is needed: an emulated one is slow.
laptop.start()
boot(a)
boot(laptop)
with subtest("the plugin runs in every Docker, confined and with no rights"):
    ready(a, "notshared", "mesh")

with subtest("a port opens when a container publishes it and closes when it stops"):
    a.succeed(f"{at('notshared')} network create front")
    a.succeed(f"{at('notshared')} run -d --name web --network front -p 8080:80 tiny:1")
    opens(a, 8080)
    # The LAN alone: a source with a public address gets there and is refused.
    a.succeed("ip route add 203.0.113.0/24 dev eth1")
    laptop.succeed("ping -c 1 -W 10 -I 203.0.113.9 192.168.1.1")
    laptop.fail(answers(a, 8080, "--interface 203.0.113.9"))
    a.succeed(f"{at('notshared')} stop -t 1 web")
    closes(a, 8080)
    a.succeed(f"{at('notshared')} start web")
    opens(a, 8080)

with subtest("a firewall loaded again keeps the port open"):
    a.succeed("systemctl reload firewall")
    opens(a, 8080)
    a.succeed("systemctl restart firewall")
    opens(a, 8080)

with subtest("UDP is opened as UDP"):
    a.succeed(
        f"{at('notshared')} run -d --name echo --network front -p 5300:53/udp tiny:1"
        " nc -u -l -p 53 -e cat"
    )
    a.wait_until_succeeds(f"{chain} | grep -q -- '-p udp .*--dport 5300 '", timeout=60)
    a.fail(f"{chain} | grep -q -- '-p tcp .*--dport 5300 '")
    laptop.wait_until_succeeds(
        f"echo salmon | socat -t 20 - UDP:{ip['a']}:5300,sourceport=5555 | grep -q salmon", timeout=180
    )

with subtest("a port for its Docker alone, or not published, stays shut"):
    a.succeed(f"{at('notshared')} run -d --name inside --network front -p 127.0.0.1:8081:80 tiny:1")
    a.succeed(f"{at('notshared')} run -d --name quiet --network host tiny:1 httpd -f -p 8082 -h /")
    # pasta listens for both on the box, so only the firewall is in the way.
    for port in ["8081", "8082"]:
        a.wait_until_succeeds(f"ss -ltn | grep -q '0.0.0.0:{port} '", timeout=120)
    # Published after them, so the plugin has looked at both by then.
    a.succeed(f"{at('notshared')} run -d --name last --network front -p 8083:80 tiny:1")
    opens(a, 8083)
    laptop.fail(answers(a, 8081))
    laptop.fail(f"curl -fsS --max-time 5 http://{ip['a']}:8082/")
    rules = a.succeed(chain)
    assert "8081" not in rules and "8082" not in rules, rules

with subtest("no Docker opens a port it does not hold"):
    a.succeed("systemctl stop losos-docker-mesh")
    a.fail("journalctl -b -u losos-docker-mesh | grep -q 'Force shutdown daemon'")
    a.succeed("curl -fsS http://127.0.0.1:7000/ | grep -q own")
    a.succeed("systemd-run --unit=held --uid=docker-mesh $(which socat) TCP-LISTEN:7002,fork,reuseaddr GOPEN:/dev/null")
    a.wait_until_succeeds("ss -ltn | grep -q ':7002 '")
    # The plugin's own words, said by its Docker's user: a port it holds, the
    # box's service, one nobody holds, and one notshared did not publish.
    says = "runuser -u docker-mesh -- socat -t 9 - UNIX-CONNECT:/run/losos-docker-ports/mesh/gate.sock"
    seen = f"for _ in $(seq 20); do {chain} | grep -q 'dport 7002 ' && break; sleep 1; done; {chain} > /tmp/asked"
    a.succeed(f"(echo 'tcp/7000 tcp/7001 tcp/7002 tcp/8082'; {seen}) | {says}")
    asked = a.succeed("cat /tmp/asked")
    assert "7002" in asked, asked
    assert not any(port in asked for port in ["7000", "7001", "8082"]), asked
    closes(a, 7002)
    # A rule in place of a port ends the connection.
    a.execute(f"(echo 'tcp/7002 -j ACCEPT'; sleep 4; {chain} > /tmp/asked) | {says}")
    assert "7002" not in a.succeed("cat /tmp/asked")
    a.succeed("journalctl -b -u losos-docker-ports | grep -q 'not a list of ports'")
    laptop.fail(f"curl -fsS --max-time 5 http://{ip['a']}:7000/")
    a.succeed("test -S /run/losos-docker-ports/mesh/gate.sock")
    a.fail("runuser -u docker-notshared -- test -e /run/losos-docker-ports/mesh/gate.sock")
    a.succeed("systemctl start losos-docker-mesh")

with subtest("a service of the Swarm opens on every box of it, a worker too"):
    boot(b)
    ready(b, "mesh")
    for box in boxes:
        box.wait_until_succeeds(f"{at('mesh')} info >/dev/null", timeout=900)
        # What docker/mesh-on-demand.nix opens on a box outside the mesh.
        box.succeed("iptables -w -I nixos-fw -p tcp -m multiport --dports 2377,7946 -j nixos-fw-accept")
        box.succeed("iptables -w -I nixos-fw -p udp --dport 7946 -j nixos-fw-accept")
    here = "--listen-addr 0.0.0.0:2377 --advertise-addr"
    a.succeed(f"{at('mesh')} swarm init {here} {ip['a']}")
    token = a.succeed(f"{at('mesh')} swarm join-token -q worker").strip()
    # A slow box gives up the call, and joins all the same.
    b.execute(f"{at('mesh')} swarm join {here} {ip['b']} --token {token} {ip['a']}:2377")
    b.wait_until_succeeds(f"{at('mesh')} info --format '{{{{.Swarm.LocalNodeState}}}}' | grep -qx active", timeout=600)
    a.succeed(
        f"{at('mesh')} service create --detach --no-resolve-image --name fish --mode global"
        " --publish 9090:80 tiny:1"
    )
    for box in boxes:
        opens(box, 9090, 600)
        rules = [rule for rule in box.succeed(chain).splitlines() if "9090" in rule]
        assert len(rules) == 1 and "-p tcp" in rules[0], rules
    # As modules/docker/mesh-join.nix leaves it on a box an edge let in.
    b.succeed(f"{at('mesh')} info --format '{{{{.Swarm.NodeID}}}}' > /var/lib/losos-edge-node")
    b.succeed("systemctl restart losos-docker-ports-plugin-mesh")
    # Asked again: the routing mesh also picks the other box, out of reach here.
    b.wait_until_succeeds("curl -fsS -m 5 http://127.0.0.1:9090/ | grep -q salmon", timeout=120)
    closes(b, 9090)
    opens(a, 9090)
    a.succeed(f"{at('mesh')} service rm fish")
    closes(a, 9090, 120)

with subtest("the ports go with the daemon, the plugin and the gate, and come back"):
    a.succeed("systemctl stop losos-docker-notshared")
    closes(a, 8080)
    a.succeed("systemctl start losos-docker-notshared")
    a.wait_until_succeeds(f"{at('notshared')} start web", timeout=900)
    opens(a, 8080, 300)
    a.succeed("systemctl stop losos-docker-ports")
    assert "-A" not in a.succeed(chain)
    a.succeed("curl -fsS http://127.0.0.1:8080/ | grep -q salmon")
    laptop.fail(answers(a, 8080))
    a.succeed("systemctl start losos-docker-ports")
    opens(a, 8080)
    plugin = a.succeed(f"{at('notshared')} plugin ls -q").strip()
    a.succeed(f"{at('notshared')} plugin disable --force {plugin}")
    closes(a, 8080)

print(a.execute("journalctl -b --no-pager -o cat -u losos-docker-ports")[1])
