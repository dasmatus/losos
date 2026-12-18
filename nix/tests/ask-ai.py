# The script of nix/tests/ask-ai.nix, which prepends OLD (the box built from
# an older tree, for "before" pictures) and CAPTURE (losos-capture).
import json
import os
import re
import subprocess
import time

HOST = "mattbox.local"
PASSWORD = "Correct-Horse-Battery-9"
LOG = "/var/lib/assistant-stand-in/requests.jsonl"
DOC = "Weekend.md"
TEXT = (
    "# Weekend at the allotment\n\n"
    "We meet on Saturday at nine and stay until lunch.\n\n"
    "Bring gloves, a spade and water for everyone.\n\n"
    "Eva brings the seedlings from her balcony.\n"
)
OUT = os.environ.get("out", os.getcwd())
SHOTS = f"{OUT}/shots"
os.makedirs(SHOTS, exist_ok=True)

start_all()
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)
box.wait_for_unit("nginx.service")
box.wait_for_unit("losos-cloud.service")
box.wait_for_unit("assistant-model-stand-in.service")
box.wait_for_open_port(443)
laptop.wait_for_unit("socks.service")


def curl(args):
    return laptop.succeed(f"curl -sk {args}")


def call(path, cookie=None, method="GET", data=None):
    args = f"-X {method} 'https://{HOST}{path}'"
    if cookie:
        args += f" -H 'Cookie: {cookie}'"
    if data is not None:
        args += f" -H 'Content-Type: application/json' -d '{json.dumps(data)}'"
    body, code = curl(f"-w '\\n%{{http_code}}' {args}").rsplit("\n", 1)
    return int(code), body


def ok(path, cookie, **kw):
    code, body = call(path, cookie, **kw)
    assert code in (200, 202), (path, code, body)
    return json.loads(body)


def sign_in():
    body = json.dumps({"username": "matus", "password": PASSWORD})
    head = curl(f"-D - -o /dev/null https://{HOST}/auth/api/firstfactor -H 'Content-Type: application/json' -d '{body}'")
    found = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
    assert found, head
    return found.group(1)


def requests():
    return [json.loads(line) for line in box.succeed(f"cat {LOG} || true").splitlines() if line.strip()]


SEEN = []


def answered(ask_id, cookie, timeout=900):
    deadline = time.time() + timeout
    SEEN.clear()
    while (state := ok(f"/api/assistant/asks/{ask_id}", cookie))["state"] in ("queued", "running"):
        SEEN.append(state.get("thinking"))
        assert time.time() < deadline, state
        time.sleep(2)
    return state


with subtest("claim the box, sign in, and put a document in LosOS Cloud"):
    laptop.wait_until_succeeds(f"curl -sfk https://{HOST}/api/setup/claim | jq -e .ready", timeout=900)
    code, body = call("/api/setup/claim", method="POST", data={"name": "matus", "password": PASSWORD})
    assert code == 200, (code, body)
    box.wait_for_unit("authelia-losos.service")
    box.wait_for_open_port(9091)
    box.wait_until_succeeds(f"grep -q \"domain: '{HOST}'\" /run/losos-identity/session.yml")
    cookie = None
    for _ in range(60):
        try:
            cookie = sign_in()
            break
        except AssertionError:
            time.sleep(5)
    assert cookie
    ok("/api/account", cookie, method="POST", data={"displayName": "Matus", "email": "matus@mattbox.local"})
    laptop.succeed(f"cat > /tmp/{DOC} <<'EOF'\n{TEXT}EOF")
    laptop.wait_until_succeeds(
        f"curl -sk -X PUT --data-binary @/tmp/{DOC} -H 'Cookie: {cookie}' "
        f"'https://{HOST}/cloud/api/files/content?path={DOC}' -o /dev/null -w '%{{http_code}}' | grep -q '^2'",
        timeout=1800,
    )
    files = ok("/cloud/api/files?path=", cookie)
    fid = next(e["id"] for e in files["entries"] if e["name"] == DOC)
    assert ok("/api/assistant", cookie)["ready"] is True

if not OLD:
    with subtest("the box serves no in-browser model"):
        # nginx answers a path it has no file for with the page itself;
        # the model was bytes from its own location.
        code, body = call("/ai-model/model.onnx", cookie)
        assert code == 404 or body.lstrip().lower().startswith("<!doctype html"), (code, body[:80])

    with subtest("an ask reasons first, and a repeated sentence is cut"):
        ask = ok("/api/assistant/asks", cookie, method="POST", data={
            "question": "Summarise this in a few sentences.",
            "sources": [{"title": DOC, "text": TEXT}], "lang": "en", "context": "office",
        })
        state = answered(ask["id"], cookie)
        assert state["state"] == "done", state
        assert state["repeated"] is True, state
        assert state["answer"].count("Everyone brings gloves") == 1, state
        # The page could tell the person the model was reasoning.
        assert True in SEEN, SEEN
        sent = requests()[-1]
        assert sent["think"] is True and sent["stream"] is True, sent
        assert sent["options"]["presence_penalty"] == 1.5, sent
        assert sent["options"]["stop"], sent

    with subtest("reasoning that loops is stopped and the box asks again without it"):
        before = len(requests())
        ask = ok("/api/assistant/asks", cookie, method="POST", data={
            "question": "When and where do they meet?",
            "sources": [{"title": "Lake trip", "text": "We meet at nine on Saturday at the boathouse."}],
            "lang": "en",
        })
        state = answered(ask["id"], cookie)
        assert state["state"] == "done", state
        assert state["answer"] == "They meet at nine on Saturday at the boathouse.", state
        sent = requests()[before:]
        assert [r["think"] for r in sent] == [True, False], sent

# Ask AI in Office, with the words of the document picked.
ask_steps = [
    {"waitFor": {"selector": ".cm-content"}},
    {"click": {"selector": ".cm-content"}},
    {"press": "Control+A"},
    {"click": {"selector": '[data-action="quick-ask-ai"]'}},
    {"click": {"role": "button", "name": "Summarise"}},
]
shots = [{"name": "settings-ai", "path": "/settings/ai", "waitFor": {"selector": '[data-testid="ai-pane"]'}, "settle": 1500}]
if not OLD:
    shots.append({"name": "ask-ai-thinking", "path": f"/cloud/office/{fid}",
                  "steps": ask_steps + [{"waitFor": {"selector": "text=Thinking it through…"}, "timeout": 180000}]})
shots.append({"name": "ask-ai-answer", "path": f"/cloud/office/{fid}",
              "steps": ask_steps + [{"waitFor": {"selector": "[data-slot=ai-answered-on]"}, "timeout": 1800000}],
              "settle": 1000})

with subtest("the pictures"):
    plan = {"width": 1280, "height": 900,
            "variants": [{"colorScheme": "dark", "dpr": 2, "hideCaret": True, "suffix": "dark"}],
            "shots": shots}
    with open(f"{SHOTS}/plan.json", "w") as f:
        f.write(json.dumps(plan))
    run = subprocess.run(
        [CAPTURE, "--base", f"https://{HOST}", "--plan", f"{SHOTS}/plan.json", "--out", SHOTS,
         "--user", "matus", "--password", PASSWORD, "--proxy", "socks5://127.0.0.1:1080"],
        capture_output=True, text=True, timeout=3 * 3600,
        env={**os.environ, "HOME": os.environ.get("TMPDIR", "/tmp")},
    )
    print(run.stdout, run.stderr)
    assert run.returncode == 0, run.stderr[-2000:]
