# The test script of nix/tests/store-pages.nix, which puts AFTER above it.
import json
import time

BOX = "192.168.1.1"
PASSWORD = "Correct-Horse-Battery-9"
HANGS = "dasmatus/dots"

internet.start()
internet.wait_for_unit("nginx.service")
internet.wait_for_open_port(443)
box.start()
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)
box.wait_for_unit("nginx.service")
box.wait_for_open_port(443)
laptop.start()
laptop.wait_for_unit("multi-user.target")


def capture(plan):
    laptop.succeed(
        f"losos-capture --base https://{BOX} --plan /etc/losos-test/plan-{plan}.json "
        f"--out /tmp/screens/{plan} --user matus --password '{PASSWORD}'",
        timeout=5400,
    )
    laptop.copy_from_machine(f"/tmp/screens/{plan}", "screens")
    for page in json.loads(laptop.succeed(f"cat /tmp/screens/{plan}/report.json")):
        assert page["csp"] == [], f"{plan}: the policy refused something: {page}"


with subtest("claim the box and sign in"):
    claim = json.dumps({"name": "matus", "password": PASSWORD})
    body = laptop.succeed(
        f"curl -sk -X POST https://{BOX}/api/setup/claim -H 'Host: {BOX}' "
        f"-H 'Content-Type: application/json' -d '{claim}'"
    )
    TOKEN = json.loads(body)["token"]
    box.wait_for_unit("losos-login.service")
    box.systemctl("start losos-identity-setup.service")
    box.wait_until_succeeds("systemctl is-active losos-login.service")
    box.wait_for_open_port(9091)


def api(method, path, body=None):
    data = f"-H 'Content-Type: application/json' -d '{json.dumps(body)}'" if body else ""
    out = box.succeed(
        f"curl -s --max-time 300 -w '\\n%{{http_code}}' -X {method} 'http://127.0.0.1:8082{path}' "
        f"-H 'Authorization: Bearer {TOKEN}' {data}",
        timeout=400,
    )
    text, code = out.rsplit("\n", 1)
    assert int(code) == 200, (path, code, text)
    return json.loads(text)


capture("first")

if AFTER:
    with subtest("a list answers at once while a source hangs, and names it at the end"):
        started = time.monotonic()
        skills = api("GET", "/api/store/skills")
        assert time.monotonic() - started < 10, "the list waited for a source"
        for _ in range(90):
            skills = api("GET", "/api/store/skills")
            if not skills["refreshing"]:
                break
            time.sleep(2)
        sources = {item["source"] for item in skills["items"]}
        assert skills["unread"] == [HANGS], skills["unread"]
        assert "openai/plugins" in sources, f"a tree over 2 MiB is read: {sources}"
        assert "openai/skills/skills/.curated" in sources, f"a folder with a dot is read: {sources}"

    with subtest("the services are there at once, without the ones a LosOS app replaces"):
        services = api("GET", "/api/store/services")
        assert not services["refreshing"] and services["unread"] == [], services
        rows = {item["name"]: item for item in services["items"]}
        assert len(rows) > 40, f"only {len(rows)} services"
        assert rows["Home Assistant"]["installRef"] == "homeassistant/home-assistant:latest", rows
        assert rows["Audiobookshelf"]["category"] == "media", rows["Audiobookshelf"]
        for ours in ["Syncthing", "MinIO", "Nextcloud", "Gitea", "Immich", "Mattermost"]:
            assert ours not in rows, f"{ours} does the job of a LosOS app"

with subtest("a box that is in use"):
    # Add-ons need an edge connection (nix/tests/store-gate.nix).
    box.succeed(
        "mkdir -p /run/losos && rm -f /run/losos/edge-none && "
        "printf 'LOSOS_EDGE_PATH_URL=https://edge.example\\nLOSOS_EDGE_PATH_TIER=tertiary\\n' > /run/losos/edge-path.env"
    )
    api("POST", "/api/user-apps", {
        "name": "Shopping list",
        "source": "function App() { return <p>Milk, bread, coffee</p>; }",
    })
    for item, place in [
        ("service:dockerhub:jellyfin:jellyfin", {"target": "box"}),
        ("mcp:curated:filesystem", {"target": "assistant", "assistantSlug": "losos-tag"}),
    ]:
        api("POST", "/api/store/install", {"itemId": item, **place})

capture("look")
capture("pages")
capture("phone")
capture("dialogs")
capture("basic")
if AFTER:
    with subtest("an install asks its question with JavaScript off too"):
        capture("basic-dialog")
        noscript = laptop.succeed(f"curl -sk 'https://{BOX}/apps?view=mcp' | grep noscript")
        assert "url=/basic/apps?view=mcp" in noscript, noscript
