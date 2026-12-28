# The steps of nix/tests/login-carry.nix, after nix/tests/login-box.py.
start_all()
pair = (box, late)  # noqa: F821
box = Box(*pair, "192.168.1.1")
late = Box(*reversed(pair), "192.168.1.2")

with subtest("two boxes with an authenticator app each, on the older store"):
    for machine in pair:
        machine.wait_for_unit("multi-user.target")
    box.claim()
    late.claim()
    box.back_to_the_old_store()
    late.back_to_the_old_store()

with subtest("an update carries the apps over and leaves the old file"):
    kept = box.old_factors()
    assert len(kept.splitlines()) == 2, kept
    box.start()
    box.machine.succeed("systemctl is-active losos-login-rqlite.service")
    box.wait_mark("matus", True)
    box.takes("matus", PASSWORD, box.apps[0])
    box.takes("eva", EVAS, box.apps[1])
    assert box.old_factors() == kept, kept
    marker = box.machine.succeed("stat -c '%U %a' /var/lib/losos-login/carried").strip()
    assert marker == "losos-login 600", marker

with subtest("the second step is still asked for while rqlite is down"):
    since = box.machine.succeed("date +%s").strip()
    # The path unit would bring both services back.
    box.machine.succeed("systemctl stop losos-login.path losos-login-rqlite.service")
    # lososd looks at the marks every ten seconds.
    warned = "second factors could not be read"
    box.machine.wait_until_succeeds(
        f"journalctl -u lososd.service --since @{since} | grep -q '{warned}'", timeout=120
    )
    box.wait_mark("matus", True)

with subtest("without the carry-over a password alone opens the box"):
    late.start("/specialisation/without-carry")
    late.wait_mark("matus", False)
    late.wait_mark("eva", False)
    alone = late.sign_in("matus", PASSWORD)
    assert late.opens(alone), "the loss this test is about did not happen"
    newer = late.add_app("eva", EVAS)

with subtest("the next update brings the lost app back and keeps the newer one"):
    late.start()
    late.wait_mark("matus", True)
    assert not late.opens(alone), "a session from before still opens the box"
    owner = late.takes("matus", PASSWORD, late.apps[0])
    late.takes("eva", EVAS, newer)

with subtest("a reset afterwards is not undone by a restart"):
    code, body, _ = late.ask("/api/people/two-factor/reset", owner, "POST", {"name": "eva"})
    assert code == 200, (code, body)
    late.machine.succeed("systemctl restart losos-login-carry.service losos-login.service")
    late.ready()
    late.wait_mark("eva", False)
    assert late.opens(late.sign_in("eva", EVAS)), "the reset app came back"

with subtest("an app added while the box was back on the old store comes over"):
    # As on a box that turned rqlite off after its first move.
    late.machine.succeed(f"systemctl stop {UNITS}")
    late.machine.succeed(
        f"sqlite3 {OLD} \"UPDATE totp SET created = created + 86400 WHERE name = 'eva'\""
    )
    late.start()
    late.takes("eva", EVAS, late.apps[1])
