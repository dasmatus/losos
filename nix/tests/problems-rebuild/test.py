# The test script of problems-rebuild.nix.
import json

BOX = "192.168.1.1"
PASSWORD = "Correct-Horse-Battery-9"
SWITCH = "nixos-rebuild-switch-to-configuration"

start_all()
box.wait_for_unit("lososd.service")
# lososd loads its plugins before it listens; under TCG that is minutes.
box.wait_for_open_port(8082, timeout=1200)
box.wait_for_open_port(443)
laptop.wait_for_unit("multi-user.target")

token: list[str] = []


def claim(_):
    claimed = laptop.succeed(
        f"curl -sk -X POST https://{BOX}/api/setup/claim -H 'Host: {BOX}' "
        "-H 'Content-Type: application/json' "
        f"-d '{json.dumps({'name': 'matus', 'password': PASSWORD})}'"
    )
    token.append(json.loads(claimed)["token"])
    return True


retry(claim, timeout_seconds=300)
box.wait_for_unit("losos-login.service")
box.wait_for_open_port(9091)


def api(path, method="GET"):
    return json.loads(
        box.succeed(
            f"curl -fsS -X {method} -H 'Authorization: Bearer {token[0]}' "
            f"http://127.0.0.1:8082/api/problems{path}"
        )
    )


def listed():
    found = {p["unit"]: p for p in api("")["problems"]}
    return {u: p for u, p in found.items() if "rebuild" in u or u == "eva-sync.service"}


def rebuild(job, command):
    """Runs `command` in a unit named and made as lososd makes a rebuild's."""
    box.fail(f"systemd-run --wait --setenv=PATH=$PATH --unit=losos-rebuild-{job} {command}")
    return f"losos-rebuild-{job}.service"


def switch(job):
    """A rebuild whose switch runs in a unit of its own, as nixos-rebuild's does."""
    new = box.succeed("readlink -f /run/booted-system/specialisation/broken").strip()
    return rebuild(
        job,
        "systemd-run --collect --no-ask-password --quiet --service-type=exec "
        f"--unit={SWITCH} --wait --verbose --output=cat "
        f"{new}/bin/switch-to-configuration test",
    )


def scanned():
    """Waits for two scans after now: one runs each minute."""
    box.sleep(130)
    box.wait_for_open_port(8082, timeout=1200)


with subtest("a service that stops a switch is the one entry"):
    unit = switch("20270102114009-1961-0")
    failed = box.succeed("journalctl -o cat MESSAGE_ID=d9b373ed55a64feb8242e02dbe79a49c")
    print(failed)
    # All three units did fail.
    for name in ("eva-sync", SWITCH, "losos-rebuild-"):
        assert name in failed, name
    box.wait_for_open_port(8082, timeout=1200)
    retry(lambda _: listed() != {}, timeout_seconds=300)
    scanned()
    print(json.dumps(listed(), indent=2))

with subtest("in a browser"):
    shot = {
        "name": "problems",
        "path": "/settings/problems",
        "waitFor": {"selector": "[data-testid=problem]"},
    }
    plan = {"width": 1280, "height": 860, "shots": [shot]}
    laptop.succeed("cat > /tmp/plan.json <<'EOF'\n" + json.dumps(plan) + "\nEOF")
    laptop.succeed(
        f"losos-capture --base https://{BOX} --plan /tmp/plan.json "
        f"--out /tmp/screens --user matus --password '{PASSWORD}'",
        timeout=1800,
    )
    laptop.copy_from_machine("/tmp/screens", "")

with subtest("its report holds the service's log and the switch"):
    assert list(listed()) == ["eva-sync.service"], listed()
    eva = listed()["eva-sync.service"]
    body = api(f"/{eva['id']}")["body"]
    print(body)
    assert "eva-sync: no calendar to read" in body, body
    assert f"**{unit}** failed because of this service." in body, body
    assert "warning: the following units failed: eva-sync.service" in body, body
    assert "mattbox" not in body, body

with subtest("dismissed, and back when it stops another rebuild"):
    api(f"/{eva['id']}/dismiss", "POST")
    assert listed()["eva-sync.service"]["dismissed"] is True
    # The service waits for its next try, so the switch leaves it alone.
    again = switch("20270103114009-1961-0")
    retry(lambda _: not listed()["eva-sync.service"]["dismissed"], timeout_seconds=300)
    assert list(listed()) == ["eva-sync.service"], listed()
    assert again in api(f"/{eva['id']}")["body"]

with subtest("a rebuild with a reason of its own is an entry of its own"):
    own = rebuild("20270104114009-1961-0", "sh -c 'echo error: syntax error >&2; exit 1'")
    retry(lambda _: own in listed(), timeout_seconds=300)
    assert sorted(listed()) == ["eva-sync.service", own], listed()
    assert "error: syntax error" in api(f"/{listed()[own]['id']}")["body"]
