# The box nix/tests/home.nix starts and what is on it, before the test's own
# script (home.py, search-actions.py); each @name@ is filled in by the Nix file.
import json
import os
import subprocess

HOST = "mattbox.local"
BASE = f"https://{HOST}"
PASSWORD = "Correct-Horse-Battery-9"
EVA_PASSWORD = "Eva-Long-Password-3"
BEFORE = @before@


def boot(machine):
    """Under TCG a whole appliance can take longer than the driver's one
    five-minute wait for its shell; one that never boots still fails."""
    machine.start()
    for attempt in range(4):
        try:
            machine.connect()
            return
        except RuntimeError as error:
            print(f"{machine.name}: no shell yet (try {attempt + 1}): {error}")
    raise RuntimeError(f"{machine.name} never gave a shell")

boot(box)
box.wait_for_unit("lososd.service")
box.wait_for_unit("losos-repos.service")
box.wait_for_unit("losos-chat.service")
box.wait_for_open_port(8082)
box.wait_for_open_port(3000)
boot(laptop)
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
    box.wait_for_unit("losos-login.service")
    box.wait_for_open_port(9091)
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

