import json
import time

API = "http://127.0.0.1:8082"
BASE = "/api/chat/super-duper-secure"
SECRET = "the quarterly tax figures are 4711"
GROUP_SECRET = "group only: the NDA draft is in the safe"
PRIVATE_SECRET = "only Matus may read: the salary review is on Friday"

start_all()
relay.wait_for_unit("smp-server.service")
relay.wait_for_open_port(5223)
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)
box.wait_for_unit("losos-super-duper-secure-messaging.service")
box.wait_for_open_port(5225)


def call(path, who=None, method="GET", data=None, token=None):
    args = f"-s -X {method} -w '\\n%{{http_code}}' '{API}{path}'"
    if token:
        args += f" -H 'Authorization: Bearer {token}'"
    if who:
        args += f" -H 'X-Losos-As: {who}'"
    if data is not None:
        args += f" -H 'Content-Type: application/json' -d '{json.dumps(data)}'"
    body, code = box.succeed(f"curl {args}").rsplit("\n", 1)
    return int(code), body


def ok(path, who, **kw):
    code, body = call(path, who, token=spare, **kw)
    assert code == 200, (path, who, code, body)
    return json.loads(body)


def until(what, check, timeout=240):
    end = time.time() + timeout
    while time.time() < end:
        found = check()
        if found:
            return found
        time.sleep(3)
    raise AssertionError(f"timed out waiting for {what}")


with subtest("the claim makes Matus, and Matus adds Eva"):
    code, body = call("/api/setup/claim", method="POST",
                      data={"name": "matus", "password": "Correct-Horse-Battery-9"})
    assert code == 200, (code, body)
    spare = json.loads(body)["token"]
    ok("/api/people", "matus", method="POST",
       data={"name": "eva", "displayName": "Eva", "email": "eva@mattbox.local",
             "password": "Eva-Long-Password-3", "groups": []})

with subtest("the database key is a sealed credential and the database is not plain SQLite"):
    box.succeed("test -s /etc/credstore.encrypted/simplex-db-key")
    box.fail("test -e /var/secrets/losos-super-duper-secure-messaging/db.key")
    assert ok(BASE, "matus")["on"] is True
    ok(f"{BASE}/chats", "matus")
    db = "/var/lib/losos-super-duper-secure-messaging/simplex_chat.db"
    box.wait_until_succeeds(f"test -s {db}")
    assert box.succeed(f"head -c 15 {db}") != "SQLite format 3", "the database is not encrypted"

with subtest("a request with nobody behind it is refused"):
    code, _ = call(BASE, token=spare)
    assert code in (401, 403), code
    code, _ = call(BASE)
    assert code == 401, code

with subtest("only root and the service's user may open simplex-chat's API"):
    probe = "timeout 5 bash -c '</dev/tcp/127.0.0.1/5225'"
    box.succeed(probe)
    box.fail(f"runuser -u nobody -- {probe}")
    # Listening on loopback alone (0100007F:1469 is 127.0.0.1:5225), and the
    # box's own LAN address is refused even to root.
    listening = box.succeed("awk '$4 == \"0A\" && $2 ~ /:1469$/ {print $2}' /proc/net/tcp /proc/net/tcp6")
    assert listening.split() == ["0100007F:1469"], listening
    lan = box.succeed("ip -4 -o addr show eth1 | awk '{print $4}' | cut -d/ -f1").strip()
    box.fail(f"timeout 5 bash -c '</dev/tcp/{lan}/5225'")

with subtest("Eva uses Matus's one-time invitation and they talk both ways"):
    link = ok(f"{BASE}/invite", "matus", method="POST", data={})["link"]
    assert link.startswith(("https://", "simplex:/")), link
    assert ok(f"{BASE}/connect", "eva", method="POST", data={"link": link}) == {"ok": True}

    def ready(who):
        chats = [c for c in ok(f"{BASE}/chats", who)["chats"] if c["kind"] == "contact"]
        return chats[0] if chats and chats[0]["ready"] else None

    to_matus = until("Eva's contact to be ready", lambda: ready("eva"))
    to_eva = until("Matus's contact to be ready", lambda: ready("matus"))
    assert to_matus["name"].startswith("matus"), to_matus
    sent = ok(f"{BASE}/send", "eva", method="POST",
              data={"kind": "contact", "id": to_matus["id"], "text": SECRET})["message"]
    assert sent["mine"] is True and sent["text"] == SECRET, sent

    def got(who, chat, text):
        msgs = ok(f"{BASE}/messages?kind={chat['kind']}&id={chat['id']}", who)["messages"]
        return [m for m in msgs if m["text"] == text and not m["mine"]]

    until("Matus to get Eva's message", lambda: got("matus", to_eva, SECRET))
    ok(f"{BASE}/send", "matus", method="POST",
       data={"kind": "contact", "id": to_eva["id"], "text": "received"})
    until("Eva to get the answer", lambda: got("eva", to_matus, "received"))

with subtest("a group made by Matus, joined by Eva from its link"):
    made = ok(f"{BASE}/group", "matus", method="POST", data={"name": "Taxes 2026"})
    ok(f"{BASE}/connect", "eva", method="POST", data={"link": made["link"]})

    def joined():
        groups = [c for c in ok(f"{BASE}/chats", "eva")["chats"] if c["kind"] == "group"]
        return groups[0] if groups and groups[0]["ready"] else None

    group = until("Eva to join the group", joined)
    assert group["name"] == "Taxes 2026", group
    time.sleep(5)
    ok(f"{BASE}/send", "matus", method="POST",
       data={"kind": "group", "id": made["id"], "text": GROUP_SECRET})
    found = until("Eva to read the group", lambda: got("eva", group, GROUP_SECRET))
    assert found[0]["from"], found

with subtest("each person sees only their own conversations"):
    private = ok(f"{BASE}/group", "matus", method="POST", data={"name": "Matus only"})
    ok(f"{BASE}/send", "matus", method="POST",
       data={"kind": "group", "id": private["id"], "text": PRIVATE_SECRET})
    code, body = call(f"{BASE}/messages?kind=group&id={private['id']}", "eva", token=spare)
    assert code != 200 and PRIVATE_SECRET not in body, (code, body)
    code, body = call(f"{BASE}/send", "eva", token=spare, method="POST",
                      data={"kind": "group", "id": private["id"], "text": "eva was here"})
    assert code != 200, (code, body)
    mine = ok(f"{BASE}/messages?kind=group&id={private['id']}", "matus")["messages"]
    texts = [m["text"] for m in mine]
    assert PRIVATE_SECRET in texts and "eva was here" not in texts, mine
    assert all(c["id"] != private["id"] for c in ok(f"{BASE}/chats", "eva")["chats"] if c["kind"] == "group")

with subtest("simplex-chat starts again after the people have used it"):
    box.systemctl("restart losos-super-duper-secure-messaging.service")
    box.wait_for_unit("losos-super-duper-secure-messaging.service")
    box.wait_for_open_port(5225)
    until("Matus's chats after the restart", lambda: len(ok(f"{BASE}/chats", "matus")["chats"]) >= 2)
    box.succeed("test $(systemctl show -P NRestarts losos-super-duper-secure-messaging.service) = 0")

with subtest("a removed person's profile goes with them"):
    assert ok(f"{BASE}/chats", "eva")["chats"], "Eva had chats before"
    ok("/api/people/remove", "matus", method="POST", data={"name": "eva"})
    ok("/api/people", "matus", method="POST",
       data={"name": "eva", "displayName": "Eva", "email": "eva@mattbox.local",
             "password": "Eva-Long-Password-4", "groups": []})
    assert ok(f"{BASE}/chats", "eva")["chats"] == [], "a new Eva inherited the old one's chats"
    assert len(ok(f"{BASE}/chats", "matus")["chats"]) >= 2
