# The script of nix/tests/ask-handbook.nix, which prepends OLD (the box built
# from an older tree, for "before" pictures), REAL (a real model answers),
# CAPTURE (losos-capture) and DIAGRAM (a JSON Canvas file).
import json
import os
import re
import shutil
import subprocess
import time

HOST = "mattbox.local"
PASSWORD = "Correct-Horse-Battery-9"
LOG = "/var/lib/assistant-stand-in/requests.jsonl"
QUESTION = "How do I back up my box?"
OUT = os.environ.get("out", os.getcwd())
SHOTS = f"{OUT}/shots"
os.makedirs(SHOTS, exist_ok=True)

start_all()
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)
box.wait_for_unit("nginx.service")
box.wait_for_unit("losos-cloud.service")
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


def asked(question, cookie, sources, timeout=900):
    made = ok("/api/assistant/asks", cookie, method="POST", data={"question": question, "sources": sources, "lang": "en"})
    deadline = time.time() + timeout
    while (state := ok(f"/api/assistant/asks/{made['id']}", cookie))["state"] in ("queued", "running"):
        assert time.time() < deadline, state
        time.sleep(2)
    assert state["state"] == "done", state
    return state


with subtest("claim the box and sign in"):
    laptop.wait_until_succeeds(f"curl -sfk https://{HOST}/api/setup/claim | jq -e .ready", timeout=900)
    code, body = call("/api/setup/claim", method="POST", data={"name": "matus", "password": PASSWORD})
    assert code == 200, (code, body)
    box.wait_for_unit("losos-login.service")
    box.wait_for_open_port(9091)
    cookie = None
    for _ in range(60):
        try:
            cookie = sign_in()
            break
        except AssertionError:
            time.sleep(5)
    assert cookie
    ok("/api/account", cookie, method="POST", data={"displayName": "Matus", "email": "matus@mattbox.local"})
    assert ok("/api/assistant", cookie)["ready"] is True

if not OLD:
    with subtest("a question about the box is answered with the handbook, and names its pages"):
        state = asked(QUESTION, cookie, [{"title": "Todo", "text": "Buy seedlings. Call Eva."}])
        pages = state["pages"]
        assert 1 <= len(pages) <= 3, state
        assert any("backup" in page["href"] for page in pages), pages
        for page in pages:
            path, _, heading = page["href"].partition("#")
            assert path.startswith("/handbook/"), page
            code, html = call(path)
            assert code == 200 and "<html" in html, (page, code)
            assert not heading or re.search(rf"id=\"?{re.escape(heading)}[\" >]", html), page

    if not REAL:
        with subtest("the model got the parts and was asked to keep to them"):
            first = requests()[0]
            turn = first["messages"][-1]["content"]
            assert "LosOS handbook" in turn and "Buy seedlings" in turn, turn
            assert turn.rstrip().endswith(QUESTION), turn
            assert first["options"]["temperature"] == 0.2, first["options"]

        with subtest("a question the handbook does not answer gets none of it"):
            state = asked("What should I buy?", cookie, [{"title": "Todo", "text": "Buy seedlings. Call Eva."}])
            assert state["pages"] == [], state
            sent = requests()[-1]
            assert "LosOS handbook" not in json.dumps(sent["messages"]), sent
            assert sent["options"]["temperature"] != 0.2, sent["options"]

# Ask AI over the whole diagram. A file with no name of its own opens as an
# untitled diagram, the way a new one stands before it is saved.
shutil.copyfile(DIAGRAM, f"{SHOTS}/.canvas")
opened = [
    {"waitFor": {"selector": "[data-testid=diagram]"}},
    {"upload": {"selector": "[data-testid=open-file]", "file": f"{SHOTS}/.canvas"}},
    {"click": {"selector": "[data-group-label]"}},
    {"press": "Control+A"},
    {"click": {"selector": '[data-action="quick-ask-ai"]'}},
]
answer = [{"waitFor": {"selector": "[data-slot=ai-answered-on]"}, "timeout": 1800000}]
shots = [
    {"name": "diagram-summary", "path": "/diagrams", "settle": 1000,
     "steps": opened + [{"click": {"role": "button", "name": "Summarise"}}] + answer},
    {"name": "handbook-question", "path": "/diagrams", "settle": 1000,
     "steps": opened + [{"fill": {"label": "Your question", "value": QUESTION}},
                        {"click": {"selector": '[data-action="ask"]'}}] + answer},
]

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

if not OLD and not REAL:
    with subtest("the diagram reached the model with its group and arrows"):
        turns = [r["messages"][-1]["content"] for r in requests()]
        drawn = next(t for t in turns if "Summarise this" in t)
        assert 'title="Untitled diagram"' in drawn, drawn
        assert "Group: How it works" in drawn, drawn
        assert "Go through the arrows" in drawn and "LosOS handbook" not in drawn, drawn
        assert '"LosOS Desktop cache" points to "KV cache on Render".' in drawn, drawn
        assert '"KV cache on Render" points to "LosOS db for paths on Neon" and' in drawn, drawn
