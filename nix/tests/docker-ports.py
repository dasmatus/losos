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
    # The LAN alone: a source with a public address is refused.
    a.succeed("ip route add 203.0.113.0/24 dev eth1")
    laptop.fail(answers(a, 8080, "--interface 203.0.113.9"))
    a.succeed(f"{at('notshared')} stop -t 1 web")
    closes(a, 8080)
    a.succeed(f"{at('notshared')} start web")
    opens(a, 8080)

with subtest("a firewall loaded again keeps the port open"):
    a.succeed("systemctl reload firewall")
    laptop.succeed(answers(a, 8080))
    a.succeed("systemctl restart firewall")
    laptop.succeed(answers(a, 8080))

with subtest("UDP is opened as UDP"):
    a.succeed(
        f"{at('notshared')} run -d --name echo --network front -p 5300:53/udp tiny:1"
        " nc -u -l -p 53 -e cat"
    )
    a.wait_until_succeeds(f"{chain} | grep -q -- '-p udp .*--dport 5300 '", timeout=60)
    a.fail(f"{chain} | grep -q -- '-p tcp .*--dport 5300 '")
    laptop.wait_until_succeeds(
        f"echo salmon | socat -t 5 - UDP:{ip['a']}:5300 | grep -q salmon", timeout=60
    )

with subtest("a port for the box alone, or not published, stays shut"):
    a.succeed(f"{at('notshared')} run -d --name inside --network front -p 127.0.0.1:8081:80 tiny:1")
    a.succeed(f"{at('notshared')} run -d --name quiet --network host tiny:1 httpd -f -p 8082 -h /")
    a.succeed("sleep 8")
    rules = a.succeed(chain)
    assert "8081" not in rules and "8082" not in rules, rules

with subtest("no Docker opens a port it does not hold"):
    # The plugin's own words, said by its Docker's user: the box's service,
    # one nobody holds, another account's, and a rule in place of a port.
    a.succeed("systemctl stop losos-docker-mesh")
    a.succeed("curl -fsS http://127.0.0.1:7000/ | grep -q own")
    says = "runuser -u docker-mesh -- socat -t 6 - UNIX-CONNECT:/run/losos-docker-ports/mesh/gate.sock"
    a.succeed(f"(echo 'tcp/7000 tcp/7001 tcp/8080'; sleep 4; {chain} > /tmp/asked) | {says}")
    asked = a.succeed("cat /tmp/asked")
    assert "7000" not in asked and "7001" not in asked, asked
    a.succeed(f"(echo 'tcp/7000 -j ACCEPT'; sleep 4; {chain} > /tmp/asked) | {says}")
    assert "7000" not in a.succeed("cat /tmp/asked")
    laptop.fail(f"curl -fsS --max-time 5 http://{ip['a']}:7000/")
    a.fail("runuser -u notshared -- test -e /run/losos-docker-ports/mesh/gate.sock")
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
    b.succeed(f"{at('mesh')} swarm join {here} {ip['b']} --token {token} {ip['a']}:2377")
    a.succeed(
        f"{at('mesh')} service create --detach --no-resolve-image --name fish --mode global"
        " --publish 9090:80 tiny:1"
    )
    for box in boxes:
        opens(box, 9090, 600)
        rules = [rule for rule in box.succeed(chain).splitlines() if "9090" in rule]
        assert len(rules) == 1 and "-p tcp" in rules[0], rules
    a.succeed(f"{at('mesh')} service rm fish")
    for box in boxes:
        closes(box, 9090, 120)

with subtest("the ports go with the daemon, the plugin and the gate, and come back"):
    a.succeed("systemctl stop losos-docker-notshared")
    closes(a, 8080)
    a.succeed("systemctl start losos-docker-notshared")
    a.wait_until_succeeds(f"{at('notshared')} start web", timeout=900)
    opens(a, 8080, 300)
    a.succeed("systemctl stop losos-docker-ports")
    assert "-A" not in a.succeed(chain)
    a.succeed("systemctl start losos-docker-ports")
    opens(a, 8080)
    plugin = a.succeed(f"{at('notshared')} plugin ls -q").strip()
    a.succeed(f"{at('notshared')} plugin disable --force {plugin}")
    closes(a, 8080)

print(a.execute("journalctl -b --no-pager -o cat -u losos-docker-ports")[1])
