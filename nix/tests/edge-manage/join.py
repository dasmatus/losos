# Read into nix/tests/edge-manage.nix, which says what each step asserts and
# sets TOKEN, edge_url and far_url.
import json
import shlex
import time

# One after another: machines booting at once without KVM miss the driver's
# wait for a shell. `far` starts when it is needed.
edge.start()
edge.wait_for_unit("losos-registrar.service")
edge.wait_until_succeeds("curl -fsS http://localhost:8443/health")
key = edge.succeed("cat /var/lib/losos-registrar/manage-key").strip()
assert len(key) == 64, f"manage key looks wrong: {key!r}"
assert edge.succeed("stat -c %a /var/lib/losos-registrar/manage-key").strip() == "600"

box.start()
box.wait_for_unit("lososd.service")
box.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health")
# A box joins a gateway once it has an owner, and one with a state file has.
box.succeed(
  "test -e /var/lib/losos/state.json"
  " || echo '{\"mode\":\"local\",\"sharing\":false}' | install -m 600 /dev/stdin /var/lib/losos/state.json"
)
admin = box.succeed("systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -").strip()

def call(machine, url, method="GET", data=None, headers=()):
    hs = " ".join(f"-H {shlex.quote(h)}" for h in headers)
    body = ""
    if data is not None:
        body = f"-H 'Content-Type: application/json' --data-binary {shlex.quote(json.dumps(data))}"
    code = machine.succeed(
        f"curl -s -o /tmp/body -w '%{{http_code}}' -X {method} {hs} {body} {shlex.quote(url)}"
    ).strip()
    return code, machine.succeed("cat /tmp/body")

def owner(method, path, data=None):
    return call(box, f"http://127.0.0.1:8082{path}", method, data, [f"Authorization: Bearer {admin}"])

def manage(method, path, data=None, k=None):
    return call(edge, f"http://127.0.0.1:8443{path}", method, data, [f"Authorization: Bearer {k or key}"])

def overrides():
    return box.succeed("cat /etc/nixos/modules/overrides.nix 2>/dev/null || true")

def edge_is(url):
    return owner("POST", "/api/edge/path", {"url": url})

def setting(name, value):
    return owner("POST", "/api/site", {"set": {name: value}})

def has(line):
    box.wait_until_succeeds(f"grep -qF {shlex.quote(line)} /etc/nixos/modules/overrides.nix", timeout=120)

# The tunnel goes down with the box's part in it, so a call fails at once; the
# gateway refuses it itself once the last heartbeat is too old.
def nothing_relayed():
    code, body = manage("GET", "/manage/api/boxes/office-box/api/site")
    assert code in ("403", "502"), (code, body)
    edge.wait_until_succeeds(
      f"curl -s -o /dev/null -w '%{{http_code}}' -H 'Authorization: Bearer {key}'"
      " 127.0.0.1:8443/manage/api/boxes/office-box/api/site | grep -q 403",
      timeout=90,
    )

# 1. The gateway is found on the LAN, and the box joins it by itself: its
#    configuration names it.
box.wait_until_succeeds(
  f"curl -fsS -H 'Authorization: Bearer {admin}' 127.0.0.1:8082/api/edge"
  " | jq -e '.path.source == \"lan\" and .manage.candidate != null"
  f" and .manage.refused == null and .manage.managedBy == \"{edge_url}\" and .manage.active == true"
  f" and ([.edges[] | select(.url == \"{edge_url}\") | .onNetwork] == [true])'",
  timeout=600,
)
code, body = owner("GET", "/api/me")
assert json.loads(body)["managedBy"]["url"] == edge_url, body
box.wait_for_unit("losos-tunnel-client.service")
box.wait_for_unit("losos-registrar-announce.service")
edge.wait_until_succeeds("jq -e '.services[\"office-box\"]' /etc/losos-tunnel/server.json", timeout=300)
port = edge.succeed(
  "jq -r '.services[\"office-box\"].bind' /etc/losos-tunnel/server.json | sed 's/.*://'"
).strip()
assert port, "no tunnel port for the box"
# The tunnel carries the box's own port 80.
edge.wait_until_succeeds(f"curl -s -o /dev/null -w '%{{http_code}}' -H 'Host: losos-manage.invalid' 127.0.0.1:{port}/ | grep -q 404")

# 2. Left: listed, not managed, nothing relayed. A call forged the way the
#    tunnel delivers one, with the box's own token, is refused by lososd.
edge.wait_until_succeeds(
  f"curl -fsS -H 'Authorization: Bearer {key}' 127.0.0.1:8443/manage/api/boxes"
  " | jq -e '[.boxes[] | .id, .managed] == [\"office-box\", true]'",
  timeout=120,
)
code, body = edge_is(None)
assert code == "200", (code, body)
code, body = owner("GET", "/api/me")
assert json.loads(body)["managedBy"] is None, body
box.fail("test -e /run/losos/edge-managed")
nothing_relayed()
code, body = setting("cloud.trashDays", "33")
assert code == "200", (code, body)
has("losos.cloud.trashDays = 33;")
# A scan later it is still out.
time.sleep(30)
code, body = owner("GET", "/api/edge")
assert json.loads(body)["manage"]["managedBy"] is None, body
code, _ = manage("GET", "/manage/api/boxes", k="0" * 64)
assert code == "401", code
code, body = call(box, "http://127.0.0.1/api/site", headers=["Host: losos-manage.invalid", f"X-Losos-Edge: {TOKEN}"])
assert code == "401", (code, body)

# 3. Loopback only (its listener is IPv4), and the header alone is nothing.
code, _ = call(edge, "http://192.168.1.1/api/site", headers=["Host: losos-manage.invalid", f"X-Losos-Edge: {TOKEN}"])
assert code == "403", code
code, _ = call(box, "http://127.0.0.1:8082/api/site", headers=["X-Losos-Via-Edge: 1", "X-Losos-Edge: wrong"])
assert code == "401", code

# 4. Connected again, by an administrator.
code, body = edge_is(edge_url)
assert code == "200", (code, body)
code, body = owner("GET", "/api/edge")
m = json.loads(body)["manage"]
assert m["active"] is True and m["managedBy"] == edge_url, m
box.wait_until_succeeds("test -e /run/losos/edge-managed", timeout=60)
edge.wait_until_succeeds(
  f"curl -fsS -H 'Authorization: Bearer {key}' 127.0.0.1:8443/manage/api/boxes"
  " | jq -e '.boxes[0].managed == true'",
  timeout=60,
)
