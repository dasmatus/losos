import json
import os
import shlex
import subprocess
import time
import urllib.parse

API = "http://127.0.0.1:8082"
SYNAPSE = "http://127.0.0.1:8008/_matrix/client"
URL = "https://mattbox.local"
PASSWORD = "Correct-Horse-Battery-9"
AS_TOKEN = "/var/secrets/losos-chat/as_token"
MODEL_LOG = "/var/lib/tag-model/requests.jsonl"
MEGOLM = {"type": "m.room.encryption", "state_key": "", "content": {"algorithm": "m.megolm.v1.aes-sha2"}}
sent = 0


def mxid(name):
    return f"@{name}:mattbox.local"


def matrix(who, method, path, body=None):
    """One client API call as `who`, through the application service."""
    mark = "&" if "?" in path else "?"
    url = f"{SYNAPSE}{path}{mark}user_id={urllib.parse.quote(mxid(who))}"
    data = "" if body is None else "-H 'Content-Type: application/json' --data " + shlex.quote(json.dumps(body))
    return json.loads(box.succeed(f"curl -s -X {method} -H \"Authorization: Bearer $(cat {AS_TOKEN})\" {data} {shlex.quote(url)}"))


def make_room(who, name, invite, state=()):
    made = matrix(who, "POST", "/v3/createRoom", {
        "name": name, "preset": "private_chat", "initial_state": list(state),
        "invite": [mxid(one) for one in invite],
    })
    return made["room_id"]


def say(who, room, body, mentions=(), relates=None, new=None):
    """Send a text message as a Matrix app does; its event id."""
    global sent
    sent += 1
    content = {"msgtype": "m.text", "body": body, "m.mentions": {"user_ids": [mxid(one) for one in mentions]}}
    if relates is not None:
        content["m.relates_to"] = relates
    if new is not None:
        content["m.new_content"] = {"msgtype": "m.text", "body": new}
    return matrix(who, "PUT", f"/v3/rooms/{urllib.parse.quote(room)}/send/m.room.message/t{sent}-{time.time_ns()}", content)["event_id"]


def member(who, room, bot):
    """The membership event of `bot`, as `who` sees it."""
    chunk = matrix(who, "GET", f"/v3/rooms/{urllib.parse.quote(room)}/members")["chunk"]
    return next((one["content"] for one in chunk if one["state_key"] == mxid(bot)), {})


def until(what, check, timeout=240):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        found = check()
        if found:
            return found
        time.sleep(2)
    raise AssertionError(f"not in {timeout} s: {what}")


def answers(room, bot):
    """The bot's finished lines in the room, oldest first."""
    page = matrix("matus", "GET", f"/v3/rooms/{urllib.parse.quote(room)}/messages?dir=b&limit=100")["chunk"]
    return [one["content"]["m.new_content"]["body"] for one in reversed(page)
            if one["sender"] == mxid(bot) and "m.new_content" in one["content"]
            and not one["content"]["m.new_content"]["body"].endswith("…")]


def asked():
    """Every prompt the model was given: its rules, which end with the one on wording, and the question."""
    lines = box.succeed(f"cat {MODEL_LOG} 2>/dev/null || true").splitlines()
    turns = [json.loads(line)["messages"] for line in lines if line]
    for turn in turns:
        assert "Slop Sans" in turn[0]["content"], turn[0]
    return [f"{turn[0]['content']}\n{turn[-1]['content']}" for turn in turns]


def lososd(token, method, path, body=None, who="matus"):
    data = "" if body is None else "-H 'Content-Type: application/json' --data " + shlex.quote(json.dumps(body))
    return json.loads(box.succeed(f"curl -sf -X {method} -H 'Authorization: Bearer {token}' -H 'X-Losos-As: {who}' {data} {API}{path}"))


def capture(name, shots):
    out = os.path.join(os.environ.get("out", os.getcwd()), name)
    plan = os.path.join(out, "plan.json")
    os.makedirs(out, exist_ok=True)
    with open(plan, "w") as f:
        json.dump({"width": 1280, "height": 800, "variants": [{"suffix": "dark", "colorScheme": "dark", "dpr": 2}], "shots": shots}, f)
    ran = subprocess.run(
        [CAPTURE, "--base", URL, "--plan", plan, "--out", out, "--proxy", "socks5://127.0.0.1:1080",
         "--user", "matus", "--password", PASSWORD],
        capture_output=True, text=True, timeout=2400,
    )
    print(ran.stdout, ran.stderr)
    assert ran.returncode == 0, ran.stderr


def boot():
    """Boot, claim the box as Matus, and wait for chat; the spare key."""
    laptop.start()
    box.start()
    laptop.wait_for_unit("socks.service")
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    box.wait_for_unit("losos-chat.service")
    claimed = box.succeed(f"curl -sf -X POST -H 'Content-Type: application/json' {API}/api/setup/claim "
                          f"-d '{{\"name\": \"matus\", \"password\": \"{PASSWORD}\"}}'")
    token = json.loads(claimed)["token"]
    chat_up(token)
    lososd(token, "POST", "/api/chat/session", {})
    return token


def chat_up(token):
    box.wait_until_succeeds(f"curl -sf -H 'Authorization: Bearer {token}' -H 'X-Losos-As: matus' {API}/api/chat | grep -q '\"available\":true'", timeout=900)
