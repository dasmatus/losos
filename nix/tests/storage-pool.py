# The script of nix/tests/storage-pool.nix, after patient-boot.py. `UI` and
# `UI_BEFORE` are set by the Nix file.
import json
import time

boxes = [alpha, beta, gamma]
names = ["alpha.local", "beta.local", "gamma.local"]
PASSWORD = "Correct-Horse-Battery-9"


def until(what, check, timeout=1200):
    deadline = time.monotonic() + timeout
    while True:
        got = check()
        if got:
            return got
        if time.monotonic() >= deadline:
            told()
            raise AssertionError(f"waited for {what}")
        time.sleep(10)


def told():
    for node in boxes:
        units = "-u losos-storage-pool -u losos-swarm-gateway -u losos-hivemind -u losos-storage-pool-leave"
        print(node.name, node.execute(f"journalctl -o cat {units} | tail -30")[1])
    print(gateway.execute("journalctl -o cat -u losos-registrar | tail -20; cat /var/lib/losos-registrar/pool.json")[1])


def ask(node, path):
    status, out = node.execute(
        f"curl -fsS --max-time 60 http://127.0.0.1:8082/api/{path} -H \"Authorization: Bearer "
        "$(systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -)\""
    )
    return json.loads(out) if status == 0 else {}


def listed(node):
    return sorted(box["name"] for box in ask(node, "hive").get("pool", []))


def others(node, among=names):
    return [name for name in among if name != f"{node.name}.local"]


def whole(node):
    """The storage as `node` tells it, once every box in it answers."""
    view = ask(node, "hive/storage")
    answering = [box["name"] for box in view.get("boxes", []) if box["on"]]
    return view if answering == names else None


def capture(name, path, ready, wait):
    plan = {
        "width": 1280,
        "height": 1100,
        "variants": [{"locale": "en-US", "colorScheme": "light", "dpr": 2, "hideCaret": True}],
        "shots": [{"name": name, "path": path, "waitFor": ready, "steps": wait, "fullPage": True}],
    }
    laptop.succeed(f"cat > /tmp/plan.json << 'PLAN'\n{json.dumps(plan)}\nPLAN")
    laptop.wait_until_succeeds(
        f"losos-capture --base https://{ALPHA} --plan /tmp/plan.json --out /tmp/screens/{name}"
        f" --user matus --password '{PASSWORD}'",
        timeout=1800,
    )


def pictures(state, wait_mesh, wait_storage):
    capture(f"{state}-mesh", "/mesh", {"selector": "[data-testid=mesh-hive]"}, wait_mesh)
    capture(f"{state}-storage", "/storage", {"selector": "[data-task=add-disk]"}, wait_storage)


# One after another: five VMs started at once under TCG can miss the driver's
# wait for a shell.
for machine in [gateway, *boxes]:
    boot(machine)
gateway.wait_for_unit("losos-registrar.service")
for node in boxes:
    node.wait_for_unit("losos-hivemind.service")
    node.wait_for_unit("lososd.service")

with subtest("each box lists the two others, and nobody paired them"):
    for node in boxes:
        until(f"{node.name}'s list", lambda: listed(node) == others(node))
        assert ask(node, "hive")["peers"] == [], node.name

with subtest("their storage is one sum, the same on each box"):
    totals = []
    for node in boxes:
        view = until(f"{node.name}'s view of three boxes", lambda: whole(node))
        totals.append(view["total"])
        assert view["copies"] == 3 and view["room"] > 0, view
        pooled = [box["name"] for box in view["boxes"] if box["pooled"]]
        assert pooled == others(node), view
    assert max(totals) - min(totals) < 0.05 * max(totals), totals

boot(laptop)
ALPHA = alpha.succeed("ip -4 -o addr show eth1 | awk '{print $4}' | cut -d/ -f1").split()[0]

with subtest("alpha's pages show them"):
    alpha.wait_for_open_port(443)
    laptop.wait_until_succeeds(f"curl -fsSk https://{ALPHA}/api/setup/claim | grep -q ready", timeout=900)
    claim = json.dumps({"name": "matus", "password": PASSWORD})
    laptop.succeed(
        f"curl -fsSk -X POST https://{ALPHA}/api/setup/claim -H 'Content-Type: application/json' -d '{claim}'"
    )
    alpha.systemctl("start losos-identity-setup.service")
    alpha.wait_until_succeeds("systemctl is-active losos-login.service")
    alpha.wait_for_open_port(9091)
    pictures(
        "after",
        [{"waitText": "Same gateway"}],
        [{"waitFor": {"selector": "[data-mesh-storage=ready]"}}],
    )
    for old in UI_BEFORE:
        # Without this change nobody lists boxes for alpha.
        listing = json.loads(gateway.succeed("cat /var/lib/losos-registrar/pool.json"))
        alpha.succeed(
            "systemctl stop losos-storage-pool.timer losos-storage-pool.service",
            f"printf 'pool\\t%s\\n' '{listing['id']}' | losos-hivemind ask -",
        )
        until("alpha alone", lambda: listed(alpha) == [])
        alpha.succeed(f"mount --bind {old} {UI}")
        pictures("before", [{"sleep": 8000}], [{"sleep": 8000}])
        alpha.succeed(f"umount {UI}", "systemctl start losos-storage-pool.timer losos-storage-pool.service")
        until("alpha's list again", lambda: listed(alpha) == others(alpha))

with subtest("a box that is switched off stays on the list and comes back"):
    gamma.shutdown()
    until("alpha without gamma", lambda: whole(alpha) is None)
    assert listed(alpha) == others(alpha)
    gamma.start()
    until("three boxes again", lambda: whole(alpha))

with subtest("a box whose owner stops sharing leaves the list"):
    gamma.succeed(
        "mkdir -p /nix/var/nix/profiles",
        "system=$(readlink -f /run/booted-system)/specialisation/alone"
        " && ln -sfn $system /nix/var/nix/profiles/system"
        " && $system/bin/switch-to-configuration test",
        timeout=1200,
    )
    gamma.fail("systemctl is-active losos-hivemind.service")
    for node in [alpha, beta]:
        until(f"{node.name} without gamma", lambda: listed(node) == others(node, names[:2]))

laptop.copy_from_machine("/tmp/screens", "")
