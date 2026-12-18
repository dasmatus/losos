# The script of nix/tests/home.nix; each @name@ is filled in by the Nix file.
import json
import os
import subprocess

HOST = "mattbox.local"
BASE = f"https://{HOST}"
PASSWORD = "Correct-Horse-Battery-9"
EVA_PASSWORD = "Eva-Long-Password-3"
BEFORE = @before@

box.start()
box.wait_for_unit("lososd.service")
box.wait_for_unit("losos-repos.service")
box.wait_for_unit("losos-chat.service")
box.wait_for_open_port(8082)
box.wait_for_open_port(3000)
laptop.start()
laptop.wait_for_unit("socks.service")

def call(path, cookie=None, method="GET", data=None, token=None, local=False):
    url = f"http://127.0.0.1:3000/api/v1{path}" if local else f"{BASE}{path}"
    args = f"-sk -X {method} -w '\\n%{{http_code}}' '{url}'"
    if cookie:
        args += f" -H 'Cookie: {cookie}'"
    if token:
        args += f" -H 'Authorization: {token}'"
    if data is not None:
        args += " -H 'Content-Type: application/json' --data-binary @/tmp/body"
    machine = box if local else laptop
    if data is not None:
        machine.succeed(f"cat > /tmp/body <<'EOF'\n{data if isinstance(data, str) else json.dumps(data)}\nEOF")
    body, code = machine.succeed(f"curl {args}").rsplit("\n", 1)
    assert int(code) < 300, (method, path, code, body)
    return json.loads(body) if body.strip() else None

def sign_in(name, password):
    head = laptop.succeed(
        f"curl -sk -D - -o /dev/null {BASE}/auth/api/firstfactor -H 'Content-Type: application/json'"
        f" -d '{json.dumps({"username": name, "password": password})}'"
    )
    return next(l.split(": ", 1)[1].split(";")[0] for l in head.splitlines() if l.lower().startswith("set-cookie: losos_session="))

def capture(plan, out):
    run = subprocess.run(
        ["@capture@/bin/losos-capture", "--base", BASE, "--plan", plan,
         "--out", os.path.join(laptop.out_dir, out), "--user", "matus", "--password", PASSWORD,
         "--proxy", "socks5://127.0.0.1:1080"],
        capture_output=True, text=True, timeout=3600,
    )
    print(run.stdout, run.stderr)
    assert run.returncode == 0, f"{out}: {run.stderr[-2000:]}"

with subtest("Matus claims the box, and Eva is added"):
    laptop.wait_until_succeeds(f"curl -sfk {BASE}/api/setup/claim | jq -e .ready", timeout=900)
    call("/api/setup/claim", method="POST", data={"name": "matus", "password": PASSWORD})
    box.wait_for_unit("authelia-losos.service")
    box.wait_for_open_port(9091)
    box.wait_until_succeeds(f"grep -q \"domain: '{HOST}'\" /run/losos-identity/session.yml")
    matus = sign_in("matus", PASSWORD)
    call("/api/account", matus, method="POST", data={"displayName": "Matus", "email": "matus@mattbox.local"})
    call("/api/people", matus, method="POST", data={"name": "eva", "displayName": "Eva",
         "email": "eva@mattbox.local", "password": EVA_PASSWORD, "groups": ["losos-account"]})
    box.wait_until_succeeds("grep -q eva /var/lib/losos-identity/users.yml")
    laptop.wait_until_succeeds(
        f"curl -sk -o /dev/null -w '%{{http_code}}' {BASE}/auth/api/firstfactor -H 'Content-Type: application/json'"
        f" -d '{json.dumps({"username": "eva", "password": EVA_PASSWORD})}' | grep -q 200", timeout=300)
    eva = sign_in("eva", EVA_PASSWORD)

with subtest("Matus's files, repositories and issues"):
    for name, text in (("Plans.md", "# Plans\n"), ("Budget.csv", "rent,650\n"), ("Trip.md", "# Lake\n")):
        laptop.succeed(f"printf '{text}' > /tmp/{name}")
        laptop.succeed(
            f"curl -sk -X PUT --data-binary @/tmp/{name} -H 'Cookie: {matus}'"
            f" '{BASE}/cloud/api/files/content?path={name}' -o /dev/null -w '%{{http_code}}' | grep -q '^2'"
        )
    admin = "token " + box.succeed("cat /var/lib/losos-repos/admin-token").strip()
    call("/admin/users/notshared", method="PUT", data={"full_name": "Matus", "email": "matus@mattbox.local"}, token=admin, local=True)
    owner = "token " + call("/admin/users/notshared/tokens", method="POST", token=admin, local=True,
                            data={"name": "seed", "scopes": ["write:repository", "write:issue", "read:user"], "replace": True})["token"]
    for repo in ("garden-planner", "quiet-notes"):
        call("/user/repos", method="POST", token=owner, local=True, data={"name": repo, "private": True})
    git = "git -c user.name=Matus -c user.email=matus@mattbox.local"
    url = f"http://x:{owner.split()[1]}@127.0.0.1:3000/notshared"
    box.succeed(
        "mkdir -p /tmp/g && cd /tmp/g && git init -q -b main && echo '# Garden' > README.md && git add -A"
        f" && {git} commit -qm 'Start' && {git} push -q {url}/garden-planner.git main"
        f" && {git} push -q {url}/quiet-notes.git main"
        " && git checkout -qb watering && echo 'Water at six.' >> README.md && git add -A"
        f" && {git} commit -qm 'Water at six' && {git} push -q {url}/garden-planner.git watering"
    )
    call("/repos/notshared/garden-planner/pulls", method="POST", token=owner, local=True,
         data={"title": "Water the beds at six", "head": "watering", "base": "main", "body": ""})
    call("/tracker/projects", method="POST", token=owner, local=True, data={"name": "Garden", "key": "GAR"})
    for title in ("Fix the rain barrel tap", "Order compost"):
        call("/tracker/issues", method="POST", token=owner, local=True,
             data={"project": "GAR", "title": title, "assignee": "notshared"})

with subtest("the Overview greets Matus with their own things, with and without a script"):
    # Synapse's first directory search is slow under TCG; the no-JS page
    # reads the same list inside the plugin's 30 s budget, so warm it first.
    laptop.wait_until_succeeds(
        f"curl -sfk -m 10 -H 'Cookie: {matus}' {BASE}/api/chat/people | jq -e .people", timeout=900)
    capture("@overview@", "after")
    capture("@noScript@", "after-no-js")
    if BEFORE:
        box.succeed("/run/booted-system/specialisation/before/bin/switch-to-configuration test >&2")
        box.wait_for_open_port(8082)
        capture("@overviewBefore@", "before")
        capture("@noScriptBefore@", "before-no-js")
        box.succeed("/run/booted-system/bin/switch-to-configuration test >&2")
        box.wait_for_open_port(8082)

with subtest("a quick message reaches Eva, end-to-end encrypted"):
    capture("@message@", "message")
    e = call("/api/chat/session", eva, method="POST", data={})
    sync = call("/_matrix/client/v3/sync?timeout=0", eva, token=f"Bearer {e['accessToken']}")
    rooms = sync["rooms"].get("invite", {})
    assert rooms, sync
    room = next(iter(rooms))
    call(f"/_matrix/client/v3/rooms/{room}/join", eva, method="POST", data={}, token=f"Bearer {e['accessToken']}")
    msgs = call(f"/_matrix/client/v3/rooms/{room}/messages?dir=b&limit=20", eva, token=f"Bearer {e['accessToken']}")
    sent = [m for m in msgs["chunk"] if m["sender"] == "@matus:mattbox.local" and m["type"] in ("m.room.encrypted", "m.room.message")]
    assert sent, msgs
    assert all(m["type"] == "m.room.encrypted" for m in sent), sent
