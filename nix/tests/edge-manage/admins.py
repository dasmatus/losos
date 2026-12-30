# 8. The gateway's named admins, and the box's own list of what they changed.
import base64
import hashlib
import hmac
import struct

def app_code(secret):
    """What the authenticator app shows now, by the edge's clock."""
    now = int(edge.succeed("date +%s").strip()) // 30
    made = hmac.new(base64.b32decode(secret + "=" * (-len(secret) % 8)), struct.pack(">Q", now), hashlib.sha1).digest()
    start = made[-1] & 15
    return f"{(struct.unpack('>I', made[start:start + 4])[0] & 0x7FFFFFFF) % 1000000:06}"

password = "Correct-horse-42"
code, body = manage("GET", "/manage/api/sign-in")
assert (code, json.loads(body)["named"]) == ("200", False), (code, body)
code, body = manage("POST", "/manage/api/admins", {"name": "eva", "password": password})
assert code == "200", (code, body)
assert edge.succeed("stat -c %a /var/lib/losos-registrar/admins.json").strip() == "600"
assert password not in edge.succeed("cat /var/lib/losos-registrar/admins.json")

code, body = manage("POST", "/manage/api/sign-in", {"name": "eva", "password": "a guess"})
assert code == "403", (code, body)
code, body = manage("POST", "/manage/api/sign-in", {"name": "eva", "password": password})
assert code == "200", (code, body)
begun = json.loads(body)
typed = {"ticket": begun["ticket"], "code": app_code(begun["app"]["secret"])}
code, body = manage("POST", "/manage/api/sign-in/code", typed)
assert code == "200", (code, body)
session = json.loads(body)["token"]

code, body = manage("POST", "/manage/api/fleet", {"set": {"cloud.trashDays": "21"}}, k=session)
assert code == "200", (code, body)
has("losos.cloud.trashDays = 21;")
code, body = manage("POST", "/manage/api/boxes/office-box/api/apps/remove", {"release": "../x"}, k=session)
assert code == "400", (code, body)

def changes():
    code, body = owner("GET", "/api/edge/changes")
    assert code == "200", (code, body)
    return json.loads(body)["changes"]

kept = changes()
mine = [one for one in kept if one.get("by") == "eva"]
assert any(one["kind"] == "option" and one["value"] == "21" for one in mine), kept
assert any(one["kind"] == "call" and one["outcome"] != "ok" for one in mine), kept
assert any(one.get("by") == "manage-key" and one.get("value") == "45" for one in kept), kept
assert all(one["gateway"] == edge_url for one in kept), kept
code, body = manage("GET", "/manage/api/boxes/office-box/api/edge/changes", k=session)
assert code == "403", (code, body)

# Removed, the session is worth nothing.
code, body = manage("DELETE", "/manage/api/admins/eva")
assert code == "200", (code, body)
code, body = manage("GET", "/manage/api/fleet", k=session)
assert code == "401", (code, body)
