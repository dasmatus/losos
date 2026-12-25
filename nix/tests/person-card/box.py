# nix/tests/person-card.nix, first half: two people on a box, and what they
# have in common.
import json
import os
import shlex
import subprocess
import time

HOST = "mattbox.local"
BASE = f"https://{HOST}"
PASSWORD = "Correct-Horse-Battery-9"
EVA_PASSWORD = "Eva-Long-Password-3"
PICTURES = "/etc/losos-test/pictures"

box.start()
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)
for unit in ("nginx", "losos-chat", "losos-mail", "losos-cloud", "losos-forum"):
    box.wait_for_unit(f"{unit}.service")
box.succeed(
    f"mkdir -p {GATE} && printf 'LOSOS_EDGE_PATH_URL=https://edge.test\\nLOSOS_EDGE_PATH_TIER=tertiary\\n'"
    f" > {GATE}/edge-path.env"
)
laptop.start()
laptop.wait_for_unit("socks.service")

def ask(path, cookie=None, method="GET", data=None, token=None, upload=None):
    args = f"-sk -X {method} -w '\\n%{{http_code}}' '{BASE}{path}'"
    if cookie:
        args += f" -H 'Cookie: {cookie}'"
    if token:
        args += f" -H 'Authorization: Bearer {token}'"
    if data is not None:
        laptop.succeed(f"printf %s {shlex.quote(json.dumps(data))} > /tmp/body")
        args += " -H 'Content-Type: application/json' --data-binary @/tmp/body"
    if upload is not None:
        args += f" -H 'Content-Type: image/png' --data-binary @{upload}"
    body, code = laptop.succeed(f"curl {args}").rsplit("\n", 1)
    return int(code), body

def call(path, cookie=None, **kw):
    code, body = ask(path, cookie, **kw)
    assert code < 300, (path, code, body)
    return json.loads(body) if body.strip().startswith(("{", "[")) else None

def graph(query, cookie=None):
    """The Forum's answer: its data, and the first error or None."""
    answer = call("/api/forum/graphql", cookie, method="POST", data={"query": query})
    return answer.get("data"), next(iter(answer.get("errors", [])), None)

def sign_in(name, password):
    laptop.succeed(f"printf %s {shlex.quote(json.dumps({'username': name, 'password': password}))} > /tmp/login")
    head = laptop.wait_until_succeeds(
        f"curl -sk -D - -o /dev/null {BASE}/auth/api/firstfactor -H 'Content-Type: application/json'"
        " --data-binary @/tmp/login | grep -i '^set-cookie: losos_session='", timeout=300)
    return head.split(": ", 1)[1].split(";")[0]

def matrix(who, path, method="GET", data=None):
    cookie, token = who
    return call(f"/_matrix/client/v3{path}", cookie, method=method, data=data, token=token)

with subtest("Matus claims the box, and Eva has a profile"):
    laptop.wait_until_succeeds(f"curl -sfk {BASE}/api/setup/claim | jq -e .ready", timeout=900)
    call("/api/setup/claim", method="POST", data={"name": "matus", "password": PASSWORD})
    box.wait_for_unit("losos-login.service")
    box.wait_for_open_port(9091)
    matus = sign_in("matus", PASSWORD)
    call("/api/account", matus, method="POST", data={"displayName": "Matus", "email": "matus@mattbox.local"})
    call("/api/people", matus, method="POST", data={"name": "eva", "displayName": "Eva Novak",
         "email": "eva@mattbox.local", "password": EVA_PASSWORD, "groups": ["losos-account"]})
    box.wait_until_succeeds("grep -q eva /var/lib/losos-identity/users.yml")
    eva = sign_in("eva", EVA_PASSWORD)
    call("/api/account/picture", eva, method="PUT", upload=f"{PICTURES}/picture.png")
    call("/api/account/banner", eva, method="PUT", upload=f"{PICTURES}/banner.png")
    call("/api/account/profile", eva, method="POST",
         data={"pronouns": "she/her", "about": "Canoes, maps and too many plants.", "accent": "teal"})
    ACCOLADES = [
        {"emblem": "🛶", "title": "Crossed the lake without tipping", "note": "Third try. The camera did not make the first two."},
        {"emblem": "🪴", "title": "Kept a fern alive for a whole year", "note": ""},
        {"emblem": "🗺️", "title": "Never lost, only exploring", "note": "Ask about the bog."},
        {"emblem": "🥇", "title": "Shipped the spring release", "note": "Two weeks early, which nobody believes."},
    ]
    WORDS = {"title": "On the shelf right now", "body": "Two books about rivers and one about sheds.\nLend me yours."}
    call("/api/account/page", eva, method="POST", data={"accolades": ACCOLADES})
    call("/api/account/page", eva, method="POST", data={"words": WORDS, "showcases": ["accolades", "words", "forum"]})

with subtest("they share a direct chat and a room, and Eva has one of her own"):
    chat_matus = (matus, call("/api/chat/session", matus, method="POST", data={})["accessToken"])
    chat_eva = (eva, call("/api/chat/session", eva, method="POST", data={})["accessToken"])

    def room(owner, guest, says, **kw):
        made = matrix(owner, "/createRoom", method="POST", data=kw)["room_id"]
        if guest is not None:
            matrix(guest, f"/rooms/{made}/join", method="POST", data={})
        for number, (who, text) in enumerate(says):
            matrix(who, f"/rooms/{made}/send/m.room.message/t{number}", method="PUT",
                   data={"msgtype": "m.text", "body": text})
        return made

    MATUS_ID, EVA_ID = "@matus:mattbox.local", "@eva:mattbox.local"
    direct = room(chat_eva, chat_matus, [(chat_eva, "Did you find the paddles?"), (chat_matus, "In the shed, behind the bikes.")],
                  invite=[MATUS_ID], is_direct=True, preset="trusted_private_chat")
    matrix(chat_matus, f"/user/{MATUS_ID}/account_data/m.direct", method="PUT", data={EVA_ID: [direct]})
    trip = room(chat_matus, chat_eva, [(chat_matus, "Saturday at nine?"), (chat_eva, "Nine works. I will bring the maps.")],
                name="Lake trip", invite=[EVA_ID], preset="private_chat")
    alone = room(chat_eva, None, [], name="Eva's notes", preset="private_chat")

with subtest("Eva writes to Matus twice, one goes to the bin, and to the Forum"):
    call("/api/mail", eva)
    inbox = next(m["id"] for m in call("/api/mail", matus)["mailboxes"] if m["role"] == "inbox")
    for subject, text in (("Old plan", "Never mind this one."), ("Plan for the lake", "Two canoes, lunch on the far shore, back by five.")):
        call("/api/mail/send", eva, method="POST",
             data={"to": ["matus@mattbox.home.arpa"], "subject": subject, "text": text, "attachments": []})
    deadline = time.time() + 300
    while len(letters := {m["subject"]: m["id"] for m in call(f"/api/mail/messages?mailbox={inbox}", matus)["messages"]}) < 2:
        assert time.time() < deadline, letters
        time.sleep(2)
    call(f"/api/mail/messages/{letters['Old plan']}", matus, method="DELETE")
    sent = laptop.succeed(
        f"curl -sk -o /dev/null -w '%{{http_code}}' -H 'Cookie: {eva}' -H 'Origin: {BASE}'"
        " --data-urlencode 'title=Who has the big ladder?' --data-urlencode 'body=It was in the shed last week.'"
        f" '{BASE}/forum/c/general/topics'"
    )
    assert sent == "303", sent
