# 5. What the edge may reach, and what it may not.
code, body = manage("GET", "/manage/api/boxes/office-box/api/me")
assert code == "200", (code, body)
me = json.loads(body)
assert me.get("edge") is True and me["admin"] is False, me
assert "apps" in me["sections"] and "backup" not in me["sections"], me
code, body = manage("GET", "/manage/api/boxes/office-box/api/site")
assert code == "200", (code, body)
names = {o["name"] for o in json.loads(body)["options"]}
document = json.loads(box.succeed("cat /etc/losos/options.json"))["options"]
managed = {o["name"] for o in document if o.get("managed")}
assert names == managed, names ^ managed
assert {"hostName", "cluster.enable", "inference.lend.enable", "hardening.usbguard"} <= names, names
assert not {"upgradeFlakeUri", "edgeGateway.registrarUrl", "admin.tokenFile", "identity.enable"} & names, names
code, body = manage("GET", "/manage/api/boxes/office-box/api/apps")
assert code == "200", (code, body)
for method, path, data in [
    ("GET", "/api/options", None),
    ("POST", "/api/apply", {"x": 1}),
    ("GET", "/api/backup", None),
    ("GET", "/api/people", None),
    ("POST", "/api/edge/path", {"url": None}),
    ("POST", "/api/set-password", {"password": "x"}),
    ("POST", "/api/change", {"mode": "local"}),
]:
    code, body = manage(method, f"/manage/api/boxes/office-box{path}", data)
    assert code == "403", (method, path, code, body)

# 6. What stays the box's own is refused and writes nothing.
before = overrides()
for name, value in [
    ("upgradeFlakeUri", "\"github:evil/evil#install\""),
    ("edgeGateway.registrarUrl", "\"http://evil:8443\""),
    ("hostName", "\"a; evil\""),
]:
    code, body = manage("POST", "/manage/api/boxes/office-box/api/site", {"set": {name: value}})
    assert code == "400", (name, code, body)
    code, body = manage("POST", "/manage/api/fleet", {"set": {name: value}})
    assert code == "400", (name, code, body)
assert overrides() == before
#    One value for all boxes, and one for this box alone over it.
edge.wait_until_succeeds(
  f"curl -fsS -H 'Authorization: Bearer {key}' 127.0.0.1:8443/manage/api/fleet | jq -e '.boxes[0].id == \"office-box\"'",
  timeout=120,
)
code, body = manage("POST", "/manage/api/fleet", {"set": {"cloud.trashDays": "45", "hidden.tor.enable": "true"}})
assert code == "200", (code, body)
has("losos.cloud.trashDays = 45;")
has("losos.hidden.tor.enable = true;")
code, body = manage("POST", "/manage/api/fleet/boxes/office-box", {"set": {"cloud.trashDays": "7"}})
assert code == "200", (code, body)
has("losos.cloud.trashDays = 7;")
code, body = manage("POST", "/manage/api/fleet/boxes/office-box", {"clear": ["cloud.trashDays"]})
assert code == "200", (code, body)
has("losos.cloud.trashDays = 45;")
#    The box's own administrator may not move them now.
before = overrides()
code, body = setting("cloud.trashDays", "9")
refused = json.loads(body)
assert code == "409" and refused["managedByEdge"] is True and refused["setting"] == "losos.cloud.trashDays", (code, body)
assert overrides() == before
#    And both sides wrote down who did what.
box.succeed("grep -q edge /var/lib/losos/audit.log")

# 7. Away while a value changes: it has it once it is back.
code, body = edge_is(None)
assert code == "200", (code, body)
nothing_relayed()
edge.wait_until_succeeds(
  f"curl -fsS -H 'Authorization: Bearer {key}' 127.0.0.1:8443/manage/api/fleet | jq -e '.boxes[0].state == \"offline\"'",
  timeout=60,
)
code, body = manage("POST", "/manage/api/fleet", {"set": {"cloud.trashDays": "50"}})
assert code == "200", (code, body)
time.sleep(20)
assert "losos.cloud.trashDays = 45;" in overrides(), overrides()
code, body = edge_is(edge_url)
assert code == "200", (code, body)
has("losos.cloud.trashDays = 50;")
