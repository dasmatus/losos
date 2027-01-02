# An edge gateway and a box whose owner claimed it, for edge-people.nix and
# edge-passkey.nix.
import json
import re
import shlex

OWNER = "Correct-Horse-Battery-9"
FIRST = "Brown-Salmon-River-7"
SECOND = "Silver-Coho-Upstream-3"
PEOPLE = "/var/lib/losos-identity/users.yml"

# One after another: machines booting at once without KVM miss the driver's
# wait for a shell.
edge.start()
edge.wait_for_unit("losos-registrar.service")
edge.wait_until_succeeds("curl -fsS http://localhost:8443/health")
key = edge.succeed("cat /var/lib/losos-registrar/manage-key").strip()
box.start()
box.wait_for_unit("lososd.service")
box.wait_for_unit("nginx.service")
box.wait_for_open_port(443)
LAN = box.succeed("ip -4 -o addr show eth1").split()[3].split("/")[0]

def call(machine, url, method="GET", data=None, headers=()):
    hs = " ".join(f"-H {shlex.quote(h)}" for h in headers)
    body = ""
    if data is not None:
        body = f"-H 'Content-Type: application/json' --data-binary {shlex.quote(json.dumps(data))}"
    out = machine.succeed(f"curl -sk -w '\\n%{{http_code}}' -X {method} {hs} {body} {shlex.quote(url)}")
    said, code = out.rsplit("\n", 1)
    return int(code), said

def manage(method, path, data=None):
    code, body = call(edge, f"http://127.0.0.1:8443/manage/api{path}", method, data, [f"Authorization: Bearer {key}"])
    assert code == 200, (path, code, body)
    assert "argon2id" not in body, body
    return json.loads(body)

def api(path, headers, method="GET", data=None):
    return call(edge, f"https://{LAN}{path}", method, data, headers)

def signs_in(name, password):
    """The session's cookie, or None when LosOS Login refuses."""
    data = json.dumps({"username": name, "password": password})
    head = edge.succeed(
        f"curl -sk -D - -o /dev/null https://{LAN}/auth/api/firstfactor"
        f" -H 'Content-Type: application/json' -d {shlex.quote(data)}"
    )
    found = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
    return [f"Cookie: {found.group(1)}"] if found else None

def on_box(condition):
    box.wait_until_succeeds(f"jq -e {shlex.quote(condition)} {PEOPLE}", timeout=120)

code, body = api("/api/setup/claim", [f"Host: {LAN}"], "POST", {"name": "matus", "password": OWNER})
assert code == 200, (code, body)
spare = [f"Authorization: Bearer {json.loads(body)['token']}"]
box.wait_for_unit("losos-login.service")
box.wait_for_open_port(9091)
