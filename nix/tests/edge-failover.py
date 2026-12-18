# The script of edge-failover.nix: what each step proves is in its header.
import json

home_host = "mattbox.losos.cfd"
sock = "/run/losos-hivemind/control.sock"
live = "/var/lib/losos-public-tls/live"


def ok(node, line):
    out = node.succeed(f"printf '%s\\n' '{line}' | socat -t 60 - UNIX-CONNECT:{sock}").strip()
    assert out == "ok" or out.startswith("ok\t"), f"{line.split(chr(9))[0]}: {out}"
    return out[3:]


def routes():
    return json.loads(edge.succeed("curl -fsS http://127.0.0.1:8090/traefik"))


def serves(port):
    doc = routes()
    servers = doc.get("tcp", {}).get("services", {}).get("mattbox", {})
    address = servers.get("loadBalancer", {}).get("servers", [{}])[0].get("address")
    return address == f"127.0.0.1:{port}"


def pubkey(cmd):
    return cmd + " | openssl x509 -noout -pubkey | sha256sum"


# One at a time: four VMs under TCG can miss the driver's wait.
acme.start()
acme.wait_for_unit("pebble.service")
edge.start()
edge.wait_for_unit("losos-registrar.service")
edge.wait_for_unit("traefik.service")
for node in [home, spare]:
    node.start()
    node.wait_for_unit("losos-registrar-announce.service")
    node.wait_for_unit("losos-hivemind.service")
    node.wait_for_open_port(2334)

with subtest("both boxes end their own TLS, and the owner pairs them"):
    for node, host in [(home, home_host), (spare, "sparebox.losos.cfd")]:
        # The HTTP-01 path through the edge reaches the box first.
        acme.wait_until_succeeds(f"curl -sSk https://{host}/ | grep -q served-by", timeout=300)
        node.wait_until_succeeds(
            f"systemctl start losos-public-tls.service && grep -qx {host} /var/lib/losos-public-tls/ready",
            timeout=600,
        )
    edge.wait_until_succeeds(
        "curl -fsS http://127.0.0.1:8090/traefik | jq -e '.tcp.routers.mattbox.tls.passthrough and .tcp.routers.sparebox.tls.passthrough'",
        timeout=180,
    )
    code = ok(home, "pair-show")
    assert ok(spare, f"pair-type\tws://home.local:2334\t{code}") == "home.local"

with subtest("home's certificate reaches spare, which holds it for nginx"):
    home.succeed("systemctl start losos-hivemind-tls.service")
    home.succeed(f"test -s /var/lib/losos-hivemind/tls-own/{home_host}/key.pem")
    spare.wait_until_succeeds(f"test -s /var/lib/losos-hivemind/tls-held/{home_host}/key.pem", timeout=120)
    spare.succeed("systemctl start losos-hivemind-tls.service")
    spare.succeed(f"grep -qx {home_host} /var/lib/losos-public-tls/held")
    spare.succeed("systemctl start losos-public-tls.service")
    spare.succeed(f"grep -qx {home_host} /var/lib/losos-public-tls/ready")
    assert spare.succeed(f"stat -c '%a %G' {live}/{home_host}/key.pem").strip() == "640 nginx"
    # Home never takes another box's certificate: it does not share storage.
    home.fail("ls /var/lib/losos-hivemind/tls-held/*/key.pem")
    # Both heartbeats carry hivemind's view.
    for node in [home, spare]:
        node.wait_until_succeeds("test -s /run/losos-hivemind/edge.json", timeout=60)
    spare.succeed("jq -e '.standby == true and (.peers | length) == 1' /run/losos-hivemind/edge.json")

doc = routes()
port_of = lambda name: int(doc["tcp"]["services"][name]["loadBalancer"]["servers"][0]["address"].rsplit(":", 1)[1])
home_port, spare_port = port_of("mattbox"), port_of("sparebox")
assert home_port != spare_port, doc
assert serves(home_port), routes()
acme.succeed(f"curl -fsSk https://{home_host}/ | grep -qx served-by=home")

person = "ab12cd34"
key = "5a" * 32
plan = ("failover-plan-" * 200).encode().hex()
ok(home, f"write\t{person}\t{key}\tnotes/plan.md\t{plan}")

with subtest("busy for a minute, home's people and name go to spare"):
    for i in range(8):
        home.succeed(f"systemd-run --unit=busy-{i} sh -c 'while :; do :; done'")
    home.wait_until_succeeds("grep -q . /run/losos-hivemind/candidates", timeout=600)
    # The candidate holds the person's head: reading fetches from home.
    spare.wait_until_succeeds(f"printf 'read\\t{person}\\t{key}\\tnotes/plan.md\\n' | socat -t 60 - UNIX-CONNECT:{sock} | grep -q '^ok'", timeout=180)
    edge.wait_until_succeeds(f"curl -fsS http://127.0.0.1:8090/traefik | jq -e '.tcp.services.mattbox.loadBalancer.servers[0].address == \"127.0.0.1:{spare_port}\"'", timeout=300)
    acme.wait_until_succeeds(f"curl -fsSk https://{home_host}/ | grep -qx served-by=spare", timeout=120)
    seen = acme.succeed(pubkey(f"openssl s_client -connect {home_host}:443 -servername {home_host} </dev/null 2>/dev/null")).strip()
    mine = home.succeed(pubkey(f"cat {live}/{home_host}/fullchain.pem")).strip()
    assert seen == mine, f"the visitor saw {seen}, home's own is {mine}"
    # Still passthrough: the edge has no TLS router of its own for the name.
    doc = routes()
    assert not [r for r in doc["http"]["routers"].values() if "websecure" in r["entryPoints"]], doc

with subtest("calm for five minutes, home gets its name back"):
    for i in range(8):
        home.succeed(f"systemctl stop busy-{i}.service")
    edge.wait_until_succeeds(f"curl -fsS http://127.0.0.1:8090/traefik | jq -e '.tcp.services.mattbox.loadBalancer.servers[0].address == \"127.0.0.1:{home_port}\"'", timeout=1200)
    acme.wait_until_succeeds(f"curl -fsSk https://{home_host}/ | grep -qx served-by=home", timeout=120)
