# The test script of nix/tests/deployed.nix, after deployed/box.py.
import time


NOTES = "x-losos:\n  port: 8091\nservices:\n  web:\n    image: losos-notes:latest\n"

MENDED = "x-losos:\n  port: 3333\nservices:\n  service:\n    image: losos-graphs:latest\n"


def row(name):
    found = [entry for entry in api("GET", "/api/services")["services"] if entry["name"] == name]
    return found[0] if found else None


def becomes(name, state, minutes=20, saying=""):
    for _ in range(minutes * 12):
        entry = row(name)
        if entry is not None and entry["state"] == state and saying in (entry["message"] or ""):
            return entry
        time.sleep(5)
    raise AssertionError(f"{name} is not {state}: {entry}")


with subtest("the box has two images, and installs an app and two services"):
    box.wait_until_succeeds(f"{DOCKER} info >/dev/null", timeout=900)
    for image in ["films", "notes", "graphs"]:
        box.succeed(f"{DOCKER} load < /etc/losos-test/{image}.tar.gz")
    while api("GET", "/api/store/services")["refreshing"]:
        time.sleep(2)
    api("POST", "/api/apps/compose", {"release": "notes", "title": "Notes", "compose": NOTES})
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

    with subtest("a retry keeps the reason on the page until it is over"):
        unit = f"losos-store-stack@{grafana['id']}.service"
        box.wait_until_succeeds(
            f"systemctl show {unit} | grep -qx NRestarts=1 && systemctl show {unit} | grep -qx SubState=start",
            timeout=600,
        )
        again = row("Grafana")
        assert again["state"] == "failed" and "could not be fetched" in again["message"], again

    with subtest("an app is in the same list, and stopping it is seen"):
        notes = becomes("Notes", "running")
        assert notes["kind"] == "app", notes
        assert len({films["frontPort"], grafana["frontPort"], notes["frontPort"]}) == 3
        service = box.succeed(f"{DOCKER} service ls --format '{{{{.Name}}}}' | grep ^app-notes").strip()
        box.succeed(f"{DOCKER} service scale --detach {service}=0")
        becomes("Notes", "stopped")
        box.succeed(f"{DOCKER} service scale --detach {service}=1")
        becomes("Notes", "running")

    with subtest("nothing of a service's settings is in the answer"):
        for entry in api("GET", "/api/services")["services"]:
            assert set(entry) == {"key", "kind", "id", "name", "runAs", "state", "message", "frontPort"}, entry

    with subtest("the pin set in the browser is kept, and opens the page"):
        capture("pin")
        assert api("GET", "/api/pins")["pins"] == [{"kind": "service", "install": films["id"]}]
        capture("why")
else:
    # An older box read a new record at its next boot only.
    box.succeed("systemctl restart losos-store-sync")
    held = "/var/lib/losos-stacks/held"
    box.wait_until_succeeds(f"ls {held} | grep -q ^store-", timeout=600)
    box.wait_until_succeeds(f"{DOCKER} ps | grep -q store-", timeout=1200)

for plan in ["basic", "pages", "phone"]:
    capture(plan)

if AFTER:
    with subtest("a broken service is mended by hand in the browser"):
        path = f"/api/store/installed/{grafana['id']}/compose"
        stores = api("GET", path)
        assert not stores["own"] and "grafana" in stores["compose"], stores
        capture("mend")
        mended = becomes("Grafana", "running")
        laptop.wait_until_succeeds(f"curl -fs http://{BOX}:{mended['frontPort']}/ | grep -q 'Films on this box'", timeout=600)
        # A version is kept as one that worked once its whole start is over.
        box.wait_until_succeeds(f"grep -q running /var/lib/losos/store/deploys/{grafana['id']}.json", timeout=600)
        ours = api("GET", path)
        assert ours["own"] and "losos-graphs" in ours["compose"], ours

    with subtest("a version that fails leaves the last one running, to load again"):
        lost = {"compose": MENDED.replace("graphs:latest", "graphs:lost"), "revision": ours["revision"]}
        api("POST", path, lost)
        becomes("Grafana", "running", saying="losos-graphs:lost could not be fetched")
        laptop.succeed(f"curl -fs http://{BOX}:{mended['frontPort']}/")
        assert "graphs:latest" in api("GET", path)["worked"]["compose"]
        capture("worked")
        api("DELETE", path)
        becomes("Grafana", "running", saying="grafana/grafana:latest could not be fetched")
        again = api("GET", path)
        assert not again["own"] and again["compose"] == stores["compose"], again

    with subtest("a service taken off leaves the list, and its page with it"):
        api("DELETE", f"/api/store/installed/{films['id']}")
        for _ in range(60):
            if row("Jellyfin") is None:
                break
            time.sleep(5)
        assert row("Jellyfin") is None, row("Jellyfin")
        laptop.wait_until_fails(f"curl -fs --max-time 10 {page}", timeout=300)
