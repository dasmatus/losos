# The script of nix/tests/combined-storage.nix, after swarm-boxes.py. `image`,
# `UI` and `UI_BEFORE` are set by the Nix file.
PASSWORD = "Correct-Horse-Battery-9"
GIB = 1024**3
BASE = f"https://{address(alpha)}"
names = [f"{node.name}.local" for node in boxes]

def survey(node):
    """The storage as `node` tells it through lososd, asked with its spare key."""
    status, out = node.execute(
        "curl -fsS --max-time 60 http://127.0.0.1:8082/api/hive/storage -H \"Authorization: Bearer "
        "$(systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -)\""
    )
    return json.loads(out) if status == 0 else {"on": False}

def part(view, name):
    return next(box for box in view["boxes"] if box["name"] == name)

def volume(view):
    return next(iter(view["volumes"]), None)

def capture(name, steps=[]):
    """The Storage page, with Combined storage in sight unless it is the old one."""
    plan = {
        "width": 1280,
        "height": 1500,
        "variants": [{"locale": "en-US", "colorScheme": "light", "dpr": 2, "hideCaret": True}],
        "shots": [{
            "name": name,
            "path": "/storage",
            "waitFor": {"selector": "[data-task=add-disk]"},
            "steps": steps,
            "fullPage": True,
        }],
    }
    laptop.succeed(f"cat > /tmp/plan.json << 'PLAN'\n{json.dumps(plan)}\nPLAN")
    # Again after a page that timed out: without KVM the boxes can be too busy
    # to take a connection for a while.
    laptop.wait_until_succeeds(
        f"losos-capture --base {BASE} --plan /tmp/plan.json --out /tmp/screens/{name}"
        f" --user matus --password '{PASSWORD}'",
        timeout=1800,
    )

def shows(state):
    return {"waitFor": {"selector": f"[data-mesh-storage={state}]"}}

with subtest("the combined storage is there by itself, the same on every box"):
    for node in boxes:
        node.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")
        view = until(
            f"{node.name}'s view of three boxes",
            lambda: (got := survey(node))["on"] and all(box["on"] for box in got["boxes"]) and got,
        )
        assert [box["name"] for box in view["boxes"]] == names, view
        assert view["thisBox"] == f"{node.name}.local" and view["copies"] == 3, view
        assert view["volumes"] == [] and view["total"] == view["free"] + view["used"], view
        assert 0 < view["room"] <= min(box["free"] for box in view["boxes"]), view

with subtest("a volume filled on beta takes its place on all three"):
    for node in boxes:
        until(
            f"the driver on {node.name}",
            lambda: "losos" in json.loads(node.succeed(f"{docker} info --format '{{{{json .Plugins.Volume}}}}'")),
        )
    beta.succeed(f"{docker} load < {image}")
    beta.succeed(
        f"{docker} run --detach --name filler --network host"
        " --mount type=volume,src=photos,dst=/data,volume-driver=losos,volume-opt=size=1G,volume-opt=copies=3"
        " tools:1 /bin/sh -c 'head -c 100000000 /dev/urandom > /data/album && sync && touch /data/done && sync"
        " && while true; do sleep 1; date > /data/now; sync; done'",
        timeout=600,
    )
    until("the album on disk", lambda: beta.execute(f"{docker} exec filler test -e /data/done")[0] == 0)
    seen = {}
    for node in boxes:
        view = seen[node.name] = until(
            f"the volume, whole, from {node.name}",
            lambda: (got := survey(node)) and got.get("state") == "ready" and volume(got) and got,
        )
        kept = volume(view)
        assert (kept["account"], kept["name"], kept["size"]) == ("mesh", "photos", GIB), kept
        assert kept["boxes"] == names and kept["mountedOn"] == "beta.local", kept
        assert all(box["used"] > 100_000_000 for box in view["boxes"]), view
    assert volume(seen["alpha"]) == volume(seen["beta"]) == volume(seen["gamma"]), seen
    totals = [view["total"] for view in seen.values()]
    assert max(totals) - min(totals) < 0.05 * max(totals), totals
    print("the storage as alpha tells it:", json.dumps(seen["alpha"], indent=1))

# Not before the volume is made: a fourth machine starting without KVM keeps
# the boxes from answering within the five seconds a new copy has.
laptop.start()

with subtest("the page draws it, and only for who may see it"):
    laptop.wait_for_unit("multi-user.target")
    alpha.wait_for_open_port(443)
    claim = json.dumps({"name": "matus", "password": PASSWORD})
    laptop.succeed(
        f"curl -fsSk -X POST {BASE}/api/setup/claim -H 'Content-Type: application/json' -d '{claim}'"
    )
    alpha.wait_for_unit("losos-login.service")
    alpha.systemctl("start losos-identity-setup.service")
    alpha.wait_until_succeeds("systemctl is-active losos-login.service")
    alpha.wait_for_open_port(9091)
    code = laptop.succeed(f"curl -sk -o /dev/null -w '%{{http_code}}' {BASE}/api/hive/storage").strip()
    assert code == "401", code
    for old in UI_BEFORE:
        alpha.succeed(f"mount --bind {old} {UI}")
        capture("before")
        alpha.succeed(f"umount {UI}")
    capture("after", [shows("ready"), {"waitText": "3 of 3 copies"}])
    handbook_pictures(laptop, BASE, "matus", PASSWORD, [{
        "name": "mesh-storage",
        "path": "/storage",
        "waitFor": {"selector": "[data-mesh-storage=ready]"},
        "steps": [{"scroll": {"selector": "[data-testid=mesh-storage]"}}],
    }])

with subtest("gamma loses power: the volume is safe, but new data has no room"):
    gamma.crash()
    for node in [alpha, beta]:
        view = until(
            f"{node.name} without gamma",
            lambda: (got := survey(node)) and got.get("state") == "degraded" and not part(got, "gamma.local")["on"] and got,
        )
        assert volume(view)["current"] == ["alpha.local", "beta.local"], view
        assert (view["copies"], view["room"]) == (3, 0), view
        gone = part(view, "gamma.local")
        assert gone["free"] == gone["used"] == 0, view
    capture("gamma-off", [shows("degraded"), {"waitText": "2 of 3 copies"}])

with subtest("gamma is back and its copy catches up"):
    gamma.start()
    gamma.wait_for_unit("losos-hivemind.service")
    until("three whole copies again", lambda: survey(alpha).get("state") == "ready")
    assert survey(alpha)["room"] > 0

laptop.copy_from_machine("/tmp/screens", "")
