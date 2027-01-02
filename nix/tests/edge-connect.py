# Read into nix/tests/edge-connect.nix, which says what each step asserts.
import json
import shlex

units = ["losos-tunnel-client.service", "losos-registrar-announce.service"]
boxes = {"boxa": boxa, "boxb": boxb}
tokens = {}
gateway = "http://edge.local:8443"


def call(machine, url, token=None, method="GET", data=None, host=None):
    args = ["curl", "-sk", "--max-time", "15", "-o", "/tmp/body", "-w", "%{http_code}", "-X", method, url]
    if token is not None:
        args += ["-H", f"Authorization: Bearer {token}"]
    if host is not None:
        args += ["-H", f"Host: {host}"]
    if data is not None:
        args += ["-H", "Content-Type: application/json", "--data-binary", json.dumps(data)]
    code = machine.execute(" ".join(shlex.quote(arg) for arg in args))[1].strip()
    return code, machine.execute("cat /tmp/body")[1]


def owner(name, method, path, data=None):
    return call(boxes[name], f"http://127.0.0.1:8082{path}", tokens[name], method, data)


def manage_of(name):
    code, body = owner(name, "GET", "/api/edge")
    assert code == "200", (name, code, body)
    return json.loads(body)["manage"]


def connect(name, url):
    code, body = owner(name, "POST", "/api/edge/path", {"url": url})
    assert code == "200", (name, code, body)


def until(name, what, timeout=180):
    with boxes[name].nested(f"{name}: waiting for the gateway's answer"):
        retry(lambda _: what(manage_of(name)), timeout_seconds=timeout)


def set_option(name, value):
    return owner(name, "POST", "/api/site", {"set": {"cloud.trashDays": value}})


def linked(name):
    return [unit for unit in units if boxes[name].execute(f"systemctl is-active {unit}")[1].strip() == "active"]


# 1. Found, and no more than that.
edge.start()
edge.wait_for_unit("losos-registrar.service")
edge.wait_until_succeeds("curl -fsS http://localhost:8443/health")
key = edge.succeed("cat /var/lib/losos-registrar/manage-key").strip()
for name, machine in boxes.items():
    machine.start()
    machine.wait_for_unit("nginx.service")
    machine.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health")
    # The owner claimed it in the first-run wizard.
    machine.succeed(
        "systemctl stop lososd.service; install -d -m 0700 /var/lib/losos;"
        " printf '%s' '{\"mode\":\"local\",\"sharing\":false,\"rebuild\":null,\"claimed\":true}'"
        " > /var/lib/losos/state.json; systemctl start lososd.service"
    )
    machine.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health")
    tokens[name] = machine.succeed(
        "systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -"
    ).strip()
for name in boxes:
    until(name, lambda manage: manage["candidate"] is not None, timeout=300)
    assert manage_of(name)["managedBy"] is None
    assert linked(name) == [], (name, linked(name))
listed = json.loads(call(edge, "http://127.0.0.1:8443/manage/api/boxes", key)[1])["boxes"]
assert listed == [], listed

# 2. A gateway that does not take the box: the settings stay the box's own.
edge.succeed("systemctl stop losos-registrar.service")
connect("boxa", gateway)
until("boxa", lambda manage: (manage["joining"] or {}).get("state") == "silent")
assert manage_of("boxa")["managedBy"] is None
code, body = set_option("boxa", "33")
assert code == "200", (code, body)
edge.succeed("systemctl start losos-registrar.service")
until("boxa", lambda manage: manage["managedBy"] == gateway and manage["joining"] is None, timeout=300)

# 3. Managed, and both boxes are on the gateway's page.
connect("boxb", gateway)
until("boxb", lambda manage: manage["managedBy"] == gateway)
edge.wait_until_succeeds(
    f"curl -fsS -H 'Authorization: Bearer {key}' 127.0.0.1:8443/manage/api/boxes"
    " | jq -e '[.boxes[] | select(.managed) | .id] | sort == [\"boxa\", \"boxb\"]'",
    timeout=120,
)
for name in boxes:
    path = f"http://127.0.0.1:8443/manage/api/boxes/{name}/api/site"
    edge.wait_until_succeeds(
        f"curl -fsS -H 'Authorization: Bearer {key}' {path} -o /dev/null", timeout=120
    )
    code, body = call(edge, path, key, "POST", {"set": {"cloud.trashDays": "44"}})
    assert code in ("200", "202"), (name, code, body)
    boxes[name].wait_until_succeeds(
        "grep -qF 'losos.cloud.trashDays = 44;' /etc/nixos/modules/overrides.nix", timeout=120
    )
    code, body = set_option(name, "55")
    assert code == "409" and "managedByEdge" in body, (name, code, body)

# 4. Nothing else of the box is at the end of that link, or published.
for name in boxes:
    port = edge.succeed(
        f"jq -r '.services[\"{name}\"].bind' /etc/losos-tunnel/server.json | sed 's/.*://'"
    ).strip()
    for path in ["/", "/status.php", "/api/health", "/cloud/"]:
        code, body = call(edge, f"http://127.0.0.1:{port}{path}", host=f"{name}.losos.cfd")
        assert code == "404", (name, path, code, body)
    code, _ = call(edge, f"http://127.0.0.1:{port}/", host="losos-manage.invalid")
    assert code == "404", (name, code)
    # A call down the link without the box's own token.
    code, _ = call(edge, f"http://127.0.0.1:{port}/api/site", host="losos-manage.invalid")
    assert code == "401", (name, code)
    code, body = call(edge, "https://127.0.0.1/status.php", host=f"{name}.losos.cfd")
    assert code == "404", (name, code, body)
    # Nor does the port answer the network.
    boxes[name].fail("ss -ltnH 'sport = :8449' | grep -v '127.0.0.1:8449'")

# 5. Left.
connect("boxa", None)
until("boxa", lambda manage: manage["managedBy"] is None and manage["joining"] is None)
retry(lambda _: linked("boxa") == [], timeout_seconds=60)
code, body = set_option("boxa", "66")
assert code == "200", (code, body)
assert linked("boxb") == units, linked("boxb")
