# The test script of nix/tests/repair.nix, after deployed/box.py.
import time

SECRET = "correct-staple-battery-42"
NOTES = f"""# Mine, by hand.
x-losos:
  port: 8091
services:
  web:
    image: notes-site:latest # built last week
    environment:
      SITE_DIR: /site
      NOTES_PASSWORD: {SECRET}
      OWNER_MAIL: matus@home.example
"""
WIKI = "x-losos:\n  port: 8092\nservices:\n  web:\n    image: wiki-site:latest\n"
VAULT = "x-losos:\n  port: 8093\nservices:\n  web:\n    image: ghcr.io/example/vault:1\n"
SOURCE = "/var/lib/losos/apps/{}/source/compose.yaml"


def install_app(release, title, compose):
    api("POST", "/api/apps/compose", {"release": release, "title": title, "compose": compose})


def state(name):
    rows = api("GET", "/api/services")["services"]
    return next((row["state"] for row in rows if row["name"] == name), None)


def until(what, question, minutes=30):
    for _ in range(minutes * 6):
        answer = question()
        if answer:
            return answer
        time.sleep(10)
    raise AssertionError(f"{what} did not happen; the repairs: {api('GET', '/api/repairs')}")


def ended(name):
    """The newest attempt at this app, once it is over."""
    attempts = [one for one in api("GET", "/api/repairs")["attempts"] if one["name"] == name]
    return attempts[0] if attempts and attempts[0]["state"] != "running" else None


def restart(setting):
    """lososd again, with one more variable than modules/repair.nix gave it."""
    unit = "/run/systemd/system/lososd.service.d"
    box.succeed(
        f"mkdir -p {unit} && printf '[Service]\\nEnvironment={setting}\\n' > {unit}/{setting}.conf && "
        "systemctl daemon-reload && systemctl restart lososd"
    )
    box.wait_for_open_port(8082)


def asked():
    lines = internet.succeed(f"cat {KEPT} 2>/dev/null || true").splitlines()
    return [json.loads(line)["asked"] for line in lines]


# The switches as the pages read them; the box itself runs with them already.
SWITCHES = "  losos.ai.disable = false;\\n" + ("  losos.repair.enable = true;\\n" if AFTER else "")
box.succeed(
    "mkdir -p /etc/nixos/modules && "
    f"printf '{{ ... }}:\\n{{\\n{SWITCHES}}}\\n' > /etc/nixos/modules/overrides.nix"
)

with subtest("an app that misses a setting does not start"):
    box.wait_until_succeeds(f"{DOCKER} info >/dev/null", timeout=900)
    for image in ["notes", "wiki"]:
        box.succeed(f"{DOCKER} load < /etc/losos-test/{image}.tar.gz")
    install_app("notes", "Notes", NOTES)
    until("Notes failing", lambda: state("Notes") == "failed")

capture("broken")
capture("settings")

if AFTER:
    with subtest("the button repairs it, with the second model"):
        capture("press")
        notes = until("the repair of Notes", lambda: ended("Notes"))
        assert (notes["code"], notes["byHand"]) == ("repaired", True), notes
        assert notes["model"] == "hy4-flash-free", notes
        assert [change["name"] for change in notes["changes"]] == ["SITE_ROOT"], notes
        assert state("Notes") == "running"
        resting = [model["id"] for model in api("GET", "/api/repairs")["models"] if model["until"]]
        assert resting == ["deepseek-v4.1-flash-free"], resting

    with subtest("its file is the owner's own, with one line more"):
        text = box.succeed(f"cat {SOURCE.format('notes')}")
        for part in ["# Mine, by hand.", "# built last week", SECRET, 'SITE_ROOT: "/site"']:
            assert part in text, (part, text)

    with subtest("nothing private was sent"):
        questions = asked()
        assert [one["model"] for one in questions] == ["deepseek-v4.1-flash-free", "hy4-flash-free"]
        for question in questions:
            text = json.dumps(question)
            assert "SITE_ROOT is not set" in text, text
            for private in [SECRET, "home.example", "mattbox", "Notes on", "192.168."]:
                assert private not in text, (private, text)
            tools = {tool["function"]["name"] for tool in question.get("tools", [])}
            assert tools <= {"webfetch", "websearch"}, tools

    with subtest("the container's user reaches neither the box nor the LAN"):
        curl = "curl -sk --max-time 10 -o /dev/null"
        user = "setpriv --reuid=8010 --regid=8010 --clear-groups"
        box.succeed(f"{user} {curl} https://opencode.ai/")
        lan = internet.succeed("ip -4 -o addr show eth1 | grep -o '192.168.1.[0-9]*/' | tr -d /").strip()
        box.succeed(f"{curl} https://{lan}/")
        for address in [f"https://{lan}/", f"https://{BOX}/", "http://127.0.0.1:8082/api/health", "http://198.51.100.1/"]:
            box.fail(f"{user} {curl} {address}")
        assert box.succeed("ls -A /run/losos-repair").strip() == "", "a prompt was left behind"

    with subtest("a private image never reaches OpenCode, and no one has to press anything"):
        before = len(asked())
        restart("LOSOS_REPAIR_AUTOMATIC=1")
        install_app("vault", "Vault", VAULT)
        vault = until("the look at Vault", lambda: ended("Vault"), 60)
        assert (vault["state"], vault["code"], vault["byHand"]) == ("refused", "needsAccount", False), vault
        assert vault["image"] == "ghcr.io/example/vault" and vault["model"] == "", vault
        assert len(asked()) == before

    with subtest("a change that does not help is taken back"):
        install_app("wiki", "Wiki", WIKI)
        wiki = until("the repair of Wiki", lambda: ended("Wiki"), 60)
        assert (wiki["code"], wiki["changes"][0]["name"]) == ("noHelp", "WIKI_MODE"), wiki
        until("the old file", lambda: box.succeed(f"cat {SOURCE.format('wiki')}") == WIKI, 5)

    with subtest("a person's edit during a repair stays"):
        mine = "# By hand.\n" + WIKI
        body = json.dumps({"release": "wiki", "title": "Wiki", "compose": mine})
        box.succeed(f"cat > /tmp/mine.json <<'END'\n{body}\nEND")
        before = ended("Wiki")["at"]
        post = f"curl -sf -X POST -H 'Authorization: Bearer {TOKEN}' http://127.0.0.1:8082/api"
        # Refused while the old file is being started again.
        box.wait_until_succeeds(f"""{post}/repairs -d '{{"kind":"app","id":"wiki"}}'""", timeout=900)
        box.wait_until_succeeds(f"grep WIKI_MODE {SOURCE.format('wiki')}", timeout=600)
        # Refused while the change is being started.
        box.wait_until_succeeds(f"{post}/apps/compose -d @/tmp/mine.json", timeout=600)
        until("the second repair of Wiki", lambda: (ended("Wiki") or {"at": 0})["at"] > before, 30)
        assert box.succeed(f"cat {SOURCE.format('wiki')}") == mine
        assert not api("GET", "/api/repairs")["running"]

    for plan in ["history", "phone"]:
        capture(plan)

    with subtest("with AI off nothing of it is left"):
        flags = "systemctl show lososd -p Environment"
        assert "LOSOS_AI_REPAIR=1" in box.succeed(flags)
        restart("LOSOS_AI_DISABLE=1")
        assert not api("GET", "/api/repairs")["enabled"]
        code = box.succeed(
            "curl -s -o /dev/null -w '%{http_code}' -X POST http://127.0.0.1:8082/api/repairs "
            f"-H 'Authorization: Bearer {TOKEN}' -d '{{\"kind\":\"app\",\"id\":\"wiki\"}}'"
        )
        assert code == "409", code
