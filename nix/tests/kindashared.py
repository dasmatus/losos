# The script of nix/tests/kindashared.nix. `image` (the test image's
# tarball) is set by the Nix file.
import json
import shlex

BOX = "192.168.1.1"
PASSWORD = "Correct-Horse-Battery-9"
docker = "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker"


def overrides(shares):
    return (
        "{ ... }:\n{\n"
        "  losos.sharingMyStorage = false;\n"
        f"  losos.sharingLocally = {str(shares).lower()};\n"
        '  losos.hostName = "kitchenbox";\n'
        "  losos.cluster.enable = false;\n"
        "}\n"
    )


def api(method, path, data=None, ctype="application/json"):
    extra = f"-H 'Content-Type: {ctype}' --data-binary @- " if data is not None else ""
    cmd = f"curl -s -o /tmp/body -w '%{{http_code}}' -X {method} -H '{hdr}' {extra}127.0.0.1:8082{path}"
    if data is not None:
        payload = json.dumps(data) if ctype == "application/json" else data
        cmd = f"printf %s {shlex.quote(payload)} | " + cmd
    code = box.succeed(cmd).strip()
    return code, box.succeed("cat /tmp/body")


def share(on):
    code, body = api("POST", "/api/apply", overrides(on), ctype="text/plain")
    assert code == "200", f"sharingLocally = {on} answered {code}: {body!r}"
    box.wait_until_succeeds("losos-ctl status --json | jq -e '.state == \"done\"'", timeout=1200)


def swarm(node, field):
    return node.execute(f"{docker} info --format '{{{{.Swarm.{field}}}}}'")[1].strip()


def workers():
    out = gateway.execute(f"{docker} node ls --format '{{{{json .}}}}'")[1]
    nodes = [json.loads(line) for line in out.splitlines() if line.startswith("{")]
    return [n["ID"] for n in nodes if n["Status"] == "Ready" and not n["ManagerStatus"]]


def joined(_):
    here = swarm(box, "NodeID")
    return bool(here) and here in workers()


def show_box():
    print(box.execute("journalctl -o cat -u losos-swarm-gateway -u lososd | tail -40")[1])
    print(gateway.execute("journalctl -o cat -u losos-mesh-swarm -u losos-mesh-open -u losos-registrar | tail -40")[1])
    print(box.execute(f"{docker} info; cat /run/losos/swarm-gateway*")[1])


def wait_joined(what):
    with box.nested(f"waiting for {what}"):
        try:
            retry(joined, timeout_seconds=1200)
        except Exception:
            show_box()
            raise


def capture(state, plans):
    for plan in plans:
        laptop.succeed(
            f"losos-capture --base https://{BOX} --plan /etc/losos-test/plan-{plan}.json "
            f"--out /tmp/screens/{state}/{plan} --user matus --password '{PASSWORD}'",
            timeout=1800,
        )


# One after another: three VMs started at once under TCG can miss the
# driver's wait for a shell.
for m in (gateway, box, laptop):
    boot(m)
gateway.wait_for_unit("losos-registrar.service")
gateway.wait_until_succeeds("curl -fsS http://localhost:8443/health && curl -fsS http://localhost:8444/health")
# The first part is without it.
gateway.succeed("systemctl stop losos-registrar.service")
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)
box.wait_for_open_port(443)
laptop.wait_for_unit("multi-user.target")

with subtest("claim the box"):
    claim = json.dumps({"name": "matus", "password": PASSWORD})
    code = laptop.succeed(
        f"curl -sk -o /dev/null -w '%{{http_code}}' -X POST https://{BOX}/api/setup/claim "
        f"-H 'Host: {BOX}' -H 'Content-Type: application/json' -d '{claim}'"
    )
    assert code == "200", code
    box.systemctl("start losos-identity-setup.service")
    box.wait_until_succeeds("systemctl is-active losos-login.service")
    box.wait_for_open_port(9091)
    box.succeed(
        "mkdir -p /etc/nixos/modules",
        f"printf %s {shlex.quote(overrides(False))} > /etc/nixos/modules/overrides.nix",
    )
token = box.succeed("systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -").strip()
hdr = f"Authorization: Bearer {token}"

with subtest("nothing shared: neither hivemind nor the Swarm runs"):
    box.fail("systemctl is-active losos-hivemind.service")
    box.fail("systemctl is-active losos-docker-mesh.service")
    capture("off", ["light"])

with subtest("no gateway in reach: the switch is accepted and the box manages its own Swarm"):
    share(True)
    code, body = api("GET", "/api/edge")
    assert json.loads(body)["localGateway"] is False, body
    box.wait_for_unit("losos-hivemind.service")
    box.wait_until_succeeds(f"{docker} info --format '{{{{.Swarm.ControlAvailable}}}}' | grep -qx true", timeout=1200)
    # Nothing shared only with this network is sold.
    code, body = api("POST", "/api/market/listings", {"kind": "storage", "unit_price": 100, "capacity": 4})
    assert code == "409", f"a listing on a box sharing only locally answered {code}: {body!r}"
    capture("no-gateway", ["light"])

with subtest("a gateway appears: it is the manager and the box its worker"):
    gateway.succeed("systemctl start losos-registrar.service")
    gateway.wait_until_succeeds("test -s /run/losos-mesh-open/swarm.json", timeout=900)
    wait_joined("the box in the gateway's Swarm")
    # The address it gives the others is one they can reach.
    box.succeed(
        "journalctl -u losos-docker-mesh -o cat | grep 'Initializing Libnetwork Agent' | tail -n1"
        f" | grep -F 'advertise-addr={BOX} '"
    )
    assert swarm(box, "ControlAvailable") == "false"
    assert swarm(gateway, "ControlAvailable") == "true"
    box.succeed("grep -qx here /run/losos/swarm-gateway")
    before = swarm(box, "NodeID")

with subtest("what the gateway schedules runs on the box"):
    box.succeed(f"{docker} load < {image}")
    gateway.succeed(
        f"{docker} service create --detach --no-resolve-image --name web"
        " --constraint node.role==worker --network host tiny:1"
    )
    laptop.wait_until_succeeds(f"curl -fsS --max-time 5 http://{BOX}:18080/ | grep -qx from-the-gateway", timeout=900)
    capture("gateway", ["light", "dark", "phone"])
    # The box has asked the gateway several times since. It stays the same node.
    assert swarm(box, "NodeID") == before, "the box joined again with nothing changed"

with subtest("the gateway gets another address and the box follows"):
    gateway.succeed(
        "ip addr add 192.168.1.77/24 dev eth1",
        "ip addr del 192.168.1.2/24 dev eth1",
        "ip route replace default via 192.168.1.254 dev eth1",
        "systemctl restart systemd-resolved.service losos-registrar.service",
    )
    gateway.wait_until_succeeds("grep -q 192.168.1.77 /run/losos-mesh-open/swarm.json", timeout=900)
    # A connection that is still open proves nothing: the gateway's Docker
    # starts again, and the box has to find it at the new address.
    gateway.succeed("systemctl restart losos-docker-mesh.service")
    gateway.wait_until_succeeds("systemctl start losos-mesh-open.service", timeout=600)
    gateway.succeed(f"{docker} service update --detach --env-add MOVED=1 web")
    with box.nested("waiting for the gateway's change on the box"):
        try:
            box.wait_until_succeeds(
                "export DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock;"
                " docker ps -q | xargs -r docker inspect --format '{{.Config.Env}}' | grep MOVED=1",
                timeout=1200,
            )
        except Exception:
            show_box()
            raise
    wait_joined("the box in the Swarm again")
    assert swarm(box, "NodeID") == before, "the box joined again instead of following"
    laptop.wait_until_succeeds(f"curl -fsS --max-time 5 http://{BOX}:18080/ | grep -qx from-the-gateway", timeout=900)

with subtest("switched off: the box leaves the Swarm and hivemind stops"):
    share(False)
    box.fail("systemctl is-active losos-hivemind.service")
    box.fail("systemctl is-active losos-docker-mesh.service")
    box.fail("test -s /var/lib/losos-docker/mesh/data/swarm/docker-state.json")
    laptop.fail(f"curl -fsS --max-time 5 http://{BOX}:18080/")
    retry(lambda _: not workers(), timeout_seconds=600)

laptop.copy_from_machine("/tmp/screens", "")
