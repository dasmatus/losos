# The script of nix/tests/hive-pane.nix; AFTER and PLAN_PAIRED come first.
import json

# The test network numbers nodes by name: garage .1, laptop .2, mattbox .3.
BOX = "192.168.1.3"
PASSWORD = "Correct-Horse-Battery-9"

start_all()
for box in [mattbox, garage]:
    box.wait_for_unit("losos-hivemind.service")
    box.wait_until_succeeds("losos-hivemind ask peers")
mattbox.wait_for_unit("lososd.service")
# Under emulation lososd loads its plugins for a minute before it answers.
mattbox.wait_for_open_port(8082, timeout=1500)
mattbox.wait_for_unit("nginx.service")
mattbox.wait_for_open_port(443)
laptop.wait_for_unit("multi-user.target")


def capture(name, path):
    laptop.succeed(
        f"losos-capture --base https://{BOX} --plan {path} "
        f"--out /tmp/screens/{name} --user matus --password '{PASSWORD}'",
        timeout=1800,
    )


with subtest("claim mattbox and sign in"):
    claim = json.dumps({"name": "matus", "password": PASSWORD})
    out = laptop.succeed(
        f"curl -sk -w '\\n%{{http_code}}' -X POST https://{BOX}/api/setup/claim "
        f"-H 'Host: {BOX}' -H 'Content-Type: application/json' -d '{claim}'"
    )
    body, code = out.rsplit("\n", 1)
    assert code == "200", (code, body)
    mattbox.wait_for_unit("authelia-losos.service")
    mattbox.systemctl("start losos-identity-setup.service")
    mattbox.wait_until_succeeds(f"grep -q \"domain: '{BOX}'\" /run/losos-identity/session.yml")
    mattbox.wait_until_succeeds("systemctl is-active authelia-losos.service")
    mattbox.wait_for_open_port(9091)

with subtest("no paired box yet, and mattbox shows its own code"):
    capture("mesh", "/etc/losos-test/plan-mesh.json")

if AFTER:
    with subtest("the owner pairs garage by its name and the code it shows"):
        code = garage.succeed("losos-hivemind ask pair-show").strip().split("\t")[1]
        plan = json.loads(PLAN_PAIRED)
        plan["shots"][0]["steps"] = [
            {"fill": {"label": "Other box", "value": "garage.local"}},
            {"fill": {"label": "Its code", "value": code.upper()}},
            {"click": {"role": "button", "name": "Pair"}},
            {"waitText": "Paired with garage.local"},
            {"waitText": "garage.local"},
        ]
        laptop.succeed(f"echo '{json.dumps(plan)}' > /tmp/plan-paired.json")
        capture("paired", "/tmp/plan-paired.json")
        mine = mattbox.succeed("losos-hivemind ask peers").strip().split("\t")
        theirs = garage.succeed("losos-hivemind ask peers").strip().split("\t")
        assert mine[1:3] == ["garage.local", "ws://garage.local:2334"], mine
        assert theirs[1:3] == ["mattbox.local", "ws://mattbox.local:2334"], theirs

    with subtest("the edge names garage as a candidate: its row says so"):
        key = mine[3]
        mattbox.succeed(f"echo {key} > /run/losos-hivemind/candidates")
        capture("moved", "/etc/losos-test/plan-moved.json")

laptop.copy_from_machine("/tmp/screens", "")
