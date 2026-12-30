# The script of edge-sign-in.nix: what each step proves is in its header.
import json

near = f"http://{edge_ip}:8443"
far = f"--resolve edge.losos.cfd:443:{edge_ip} https://edge.losos.cfd"


def find(name):
    body = json.dumps({"name": name})
    ask = f"curl -fsS -H 'content-type: application/json' -d '{body}' {near}/sign-in/find"
    return json.loads(visitor.succeed(ask))


def lead(where, name):
    """Where the page's form sends a person."""
    form = f"curl -sSk -o /dev/null -w '%{{http_code}} %{{redirect_url}}' --data-urlencode 'name={name}' {where}/sign-in"
    return visitor.succeed(form).strip()


edge.start()
edge.wait_for_unit("losos-registrar.service")
edge.wait_for_unit("traefik.service")
edge.succeed("systemd-run --unit=wire tcpdump -i any -U -s 0 -w /tmp/wire.pcap tcp port 8443")
edge.wait_until_succeeds("test -e /tmp/wire.pcap")
for node in [den, attic, visitor]:
    node.start()
for node in [den, attic]:
    node.wait_for_unit("losos-registrar-announce.service")

with subtest("both boxes tell the edge their accounts, unreadable on the wire"):
    ask = f"curl -fsS -H 'content-type: application/json' -d '{{\"names\":[\"den\",\"attic\",\"cellar\"]}}' {near}/sign-in/boxes"
    visitor.wait_until_succeeds(f"{ask} | grep -F '[\"attic\",\"den\"]'", timeout=120)
    edge.succeed("sleep 7; systemctl stop wire.service")
    edge.succeed("grep -aq people /tmp/wire.pcap")
    edge.fail("grep -aqiE 'anna|boris|carl|Somebody' /tmp/wire.pcap")

with subtest("a name leads to a box that has it"):
    assert find("boris") == {"name": "attic", "url": "https://attic.local/"}, find("boris")
    first = find("anna")
    assert all(find("anna") == first for _ in range(5))
    assert find("anna@den")["name"] == "den"
    assert find("anna@attic")["name"] == "attic"
    # A name nobody has gets a box too, and always the same one.
    assert find("nobody") == find("nobody")
    # An account that is turned off is never named: it is a stranger's.
    assert find("carl")["name"] in ("den", "attic")

with subtest("the page, near and through Traefik"):
    visitor.succeed(f"curl -fsS {near}/sign-in | grep -F '<form'")
    assert lead(near, "boris") == "303 https://attic.local/", lead(near, "boris")
    visitor.wait_until_succeeds(f"curl -fsSk {far}/sign-in | grep -F '<form'", timeout=60)
    assert lead(far, "boris") == "303 https://attic.losos.cfd/cloud/", lead(far, "boris")
    assert lead(near, "").startswith("400"), lead(near, "")

with subtest("the box goes away, and the name leads to the other one"):
    gone, left = (den, "attic") if first["name"] == "den" else (attic, "den")
    gone.crash()
    ask = f"curl -fsS -H 'content-type: application/json' -d '{{\"name\":\"anna\"}}' {near}/sign-in/find"
    visitor.wait_until_succeeds(f"{ask} | grep -F '\"name\":\"{left}\"'", timeout=120)
