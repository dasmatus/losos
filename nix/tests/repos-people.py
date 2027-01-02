import json
import os
import re

TEAM = "https://teambox.local"
KITCHEN = "https://kitchenbox.local"
PASSWORD = "Correct-Horse-Battery-9"
REPO = "notshared/garden"
EVA = "eva@kitchenbox.local"
PAGE = f"/repos/{REPO}/settings"

for b in (teambox, kitchenbox):
    boot(b)
    for unit in ("nginx", "lososd", "losos-hivemind", "losos-chat"):
        b.wait_for_unit(f"{unit}.service")
teambox.wait_for_unit("losos-repos.service")
teambox.wait_for_open_port(3000)
boot(laptop)
admin = teambox.succeed("cat /var/lib/losos-repos/admin-token").strip()


def call(url, cookie="", method="GET", data=None):
    """The status and the JSON of one request from the laptop."""
    args = f"-o /tmp/answer -w '%{{http_code}}' -X {method} '{url}' -H 'Cookie: {cookie}'"
    if data is not None:
        args += f" -H 'Content-Type: application/json' -d '{json.dumps(data)}'"
    code = int(laptop.succeed(f"curl -sk {args}"))
    return code, json.loads(laptop.succeed("cat /tmp/answer") or "null")


def claim(base, b, name, shown):
    laptop.wait_until_succeeds(f"curl -skf {base}/api/setup/claim | jq -e .ready", timeout=900)
    code, said = call(f"{base}/api/setup/claim", method="POST", data={"name": name, "password": PASSWORD})
    assert code == 200, (code, said)
    b.wait_for_unit("losos-login.service")
    b.wait_for_open_port(9091)
    body = json.dumps({"username": name, "password": PASSWORD})
    head = laptop.succeed(
        f"curl -sk -D - -o /dev/null {base}/auth/api/firstfactor -H 'Content-Type: application/json' -d '{body}'"
    )
    found = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
    assert found, head
    code, said = call(f"{base}/api/account", found.group(1), "POST", {"displayName": shown, "email": f"{name}@box.local"})
    assert code == 200, (code, said)
    return found.group(1)


def offered(query, want="repos"):
    """Whom teambox offers Matus: each person's account and box."""
    code, said = call(f"{TEAM}/api/contacts/suggest?want={want}&q={query}", matus)
    assert code == 200, (code, said)
    return [(p.get("account"), p.get("boxName")) for p in said["contacts"]]


def forge(field, given=None, token=None):
    return repos_ok(teambox, field, given, token=token or admin)


def shared_with():
    people = forge("collaborators", repos_at(REPO), owner)
    return {p["login"]: p["permission"] for p in people}


def shoot(folder, shots, user="matus"):
    plan = json.dumps({
        "width": 1280,
        "height": 1080,
        "variants": [{"locale": "en-US", "colorScheme": "dark", "dpr": 2, "timezoneId": "Europe/Bratislava", "hideCaret": True}],
        "shots": shots,
    })
    laptop.succeed(f"cat > /tmp/{folder}.json << 'PLAN'\n{plan}\nPLAN")
    try:
        laptop.succeed(
            f"losos-capture --base {TEAM} --plan /tmp/{folder}.json --out /tmp/pics/{folder} --user {user} --password '{PASSWORD}'",
            timeout=1800,
        )
    finally:
        laptop.copy_from_machine(f"/tmp/pics/{folder}", "pics")


with subtest("Matus claims teambox, Eva kitchenbox, and Jana joins teambox"):
    matus = claim(TEAM, teambox, "matus", "Matus")
    claim(KITCHEN, kitchenbox, "eva", "Eva Novak")
    jana = {"name": "jana", "displayName": "Jana Mala", "password": PASSWORD, "groups": []}
    code, said = call(f"{TEAM}/api/people", matus, "POST", jana)
    assert code == 200, (code, said)

with subtest("Matus has a repository"):
    forge("adminAccountEnsure", {"login": "notshared", "input": {"full_name": "Matus", "email": "matus@teambox.local"}})
    wanted = {"name": "laptop", "scopes": ["write:repository", "read:user"], "replace": True}
    owner = forge("adminTokenCreate", {"login": "notshared", "input": wanted})["token"]
    forge("repoCreate", {"input": {"name": "garden", "description": "What grows where", "visibility": "private"}}, owner)

with subtest("alone, the box offers its own people"):
    assert offered("") == [("jana", None)], offered("")
    assert offered("eva") == [], offered("eva")

with subtest("paired, it offers the other box's people too"):
    code_shown = kitchenbox.succeed("losos-hivemind ask pair-show").strip().split("\t")[1]
    teambox.succeed(f"losos-hivemind ask pair-type ws://kitchenbox.local:2334 '{code_shown}'")

    def heard(_):
        return (EVA, "kitchenbox.local") in offered("eva")

    retry(heard, timeout_seconds=600)
    assert offered("") == [(EVA, "kitchenbox.local"), ("jana", None)], offered("")
    # Only LosOS Repos asks for them.
    assert offered("eva", "any") == [], offered("eva", "any")

with subtest("Jana can be given it before she ever opened LosOS Repos"):
    at = {**repos_at(REPO), "login": "jana"}
    forge("collaboratorSet", {**at, "input": {"permission": "read"}}, owner)
    assert shared_with() == {"jana": "read"}, shared_with()

with subtest("Jana has a repository of her own, and everyone may read another of Matus's"):
    hers = forge("adminTokenCreate", {"login": "jana", "input": wanted})["token"]
    forge("repoCreate", {"input": {"name": "recipes", "description": "What to cook", "visibility": "private"}}, hers)
    forge("repoCreate", {"input": {"name": "house-rules", "description": "For everyone here", "visibility": "internal"}}, owner)

# What Jana is shown: every repository she may open, and the Invited page.
LISTS = [("repositories", "/repos"), ("invited", "/repos/invited")]
TOURED = {"storage": {"losos-tour:jana": "seen"}}

if os.environ.get("LOSOS_REPOS_OLD_UI", ""):
    with subtest("the page before this change"):
        teambox.succeed(f"mount --bind {os.environ['LOSOS_REPOS_OLD_UI']} {UI}", "systemctl restart nginx")
        teambox.wait_for_open_port(443)
        shoot("before", [{"name": "settings", "path": PAGE, "waitFor": {"text": "Delete this repository"}, "settle": 1500}])
        shoot("before-jana", [{**TOURED, "name": name, "path": path, "waitFor": {"selector": "main"}, "settle": 6000} for name, path in LISTS], "jana")
        teambox.succeed(f"umount {UI}", "systemctl restart nginx")
        teambox.wait_for_open_port(443)

with subtest("in the browser, Jana's Invited page lists Matus's private repository alone"):
    row = {"waitFor": {"selector": "[data-repos] a[href='/repos/notshared/garden']"}}
    alone = {"waitFor": {"selector": "[data-invited]:has([data-repos] tbody tr:only-child a[href='/repos/notshared/garden'])"}}
    shoot("after-jana", [
        {**TOURED, "name": name, "path": path, "waitFor": {"selector": "main"}, "steps": [row, *([alone] if name == "invited" else [])], "settle": 3000}
        for name, path in LISTS
    ], "jana")

with subtest("in the browser, Matus finds Eva by name and adds her"):
    ready = {"selector": "[data-collaborator=jana]"}
    field = {"click": {"selector": "[data-collaborators] input"}}
    options = {"waitFor": {"selector": "[data-collaborators] [role=option]"}}
    shoot("after", [
        {"name": "offered", "path": PAGE, "waitFor": ready, "steps": [field, {"type": "nov"}, options], "settle": 1000},
        {"name": "settings", "path": PAGE, "waitFor": ready, "steps": [
            field, {"type": "nov"}, options,
            {"click": {"selector": "[data-collaborators] [role=option]"}},
            {"click": {"selector": "[data-collaborators] button[type=submit]"}},
            {"waitFor": {"selector": f"[data-collaborator='{EVA}']"}},
        ], "settle": 6000},
    ])
    assert shared_with() == {EVA: "write", "jana": "read"}, shared_with()
