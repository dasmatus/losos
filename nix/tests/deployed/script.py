# The test script of nix/tests/deployed.nix, after deployed/box.py.
import time


def row(name):
    found = [entry for entry in api("GET", "/api/services")["services"] if entry["name"] == name]
    return found[0] if found else None


def becomes(name, state, minutes=20):
    for _ in range(minutes * 12):
        entry = row(name)
        if entry is not None and entry["state"] == state:
            return entry
        time.sleep(5)
    raise AssertionError(f"{name} is not {state}: {entry}")


with subtest("the box has one image, and installs two services"):
    box.wait_until_succeeds(f"{DOCKER} info >/dev/null", timeout=900)
    box.succeed(f"{DOCKER} load < /etc/losos-test/films.tar.gz")
    while api("GET", "/api/store/services")["refreshing"]:
        time.sleep(2)
    install("service:dockerhub:jellyfin:jellyfin")
    install("service:dockerhub:grafana:grafana")

if AFTER:
    with subtest("a service that runs has a page the laptop opens"):
        films = becomes("Jellyfin", "running")
        assert films["kind"] == "service" and films["message"] is None, films
        page = f"http://{BOX}:{films['frontPort']}/"
        laptop.wait_until_succeeds(f"curl -fs {page} | grep -q 'Films on this box'", timeout=600)

    with subtest("one whose image cannot be fetched says so"):
        grafana = becomes("Grafana", "failed")
        assert "could not be fetched" in grafana["message"], grafana
        assert grafana["frontPort"] != films["frontPort"], (grafana, films)

    with subtest("an app is in the same list, and stopping it is seen"):
        notes = becomes("notes", "running")
        assert notes["kind"] == "app", notes
        assert len({films["frontPort"], grafana["frontPort"], notes["frontPort"]}) == 3
        service = box.succeed(f"{DOCKER} service ls --format '{{{{.Name}}}}' | grep ^app-notes").strip()
        box.succeed(f"{DOCKER} service scale --detach {service}=0")
        becomes("notes", "stopped")
        box.succeed(f"{DOCKER} service scale --detach {service}=1")
        becomes("notes", "running")

    with subtest("nothing of a service's settings is in the answer"):
        for entry in api("GET", "/api/services")["services"]:
            assert set(entry) == {"key", "kind", "id", "name", "runAs", "state", "message", "frontPort"}, entry

    with subtest("the pin set in the browser is kept, and opens the page"):
        capture("pin")
        assert api("GET", "/api/pins")["pins"] == [{"kind": "service", "install": films["id"]}]
        capture("why")
        # The pages without a script link the same address.
        drawn = laptop.succeed(
            f"curl -sk 'https://{BOX}/basic/apps' -H 'Authorization: Bearer {TOKEN}'"
        )
        assert drawn.count(f":{films['frontPort']}/") >= 2, "the row and the pin"
else:
    held = "/var/lib/losos-stacks/held"
    box.wait_until_succeeds(f"ls {held} | grep -q ^store-", timeout=600)
    box.wait_until_succeeds(f"{DOCKER} ps | grep -q store-", timeout=1200)

for plan in ["pages", "phone", "basic"]:
    capture(plan)

if AFTER:
    with subtest("a service taken off leaves the list, and its page with it"):
        api("DELETE", f"/api/store/installed/{films['id']}")
        for _ in range(60):
            if row("Jellyfin") is None:
                break
            time.sleep(5)
        assert row("Jellyfin") is None, row("Jellyfin")
        laptop.wait_until_fails(f"curl -fs --max-time 10 {page}", timeout=300)
