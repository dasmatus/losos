# The steps of nix/tests/login-carry.nix, after nix/tests/login-box.py.
OLD = "/var/lib/losos-login/sessions.sqlite3"


class CarryBox(Box):  # noqa: F821
    """A box that updates to another build and keeps the old store's file."""

    def update(self, build):
        switch = f"/run/booted-system/specialisation/{build}/bin/switch-to-configuration"
        self.machine.succeed(f"{switch} test >&2")
        self.ready()
        # The new service answers, not the old one the path unit brought back.
        pid = self.machine.succeed("systemctl show -P MainPID losos-login.service").strip()
        self.machine.succeed(f"tr '\\0' ' ' < /proc/{pid}/cmdline | grep -q -- --rqlite")

    def old_factors(self):
        """Every factor in the old file, as SQLite prints it."""
        return self.machine.succeed(
            f"sqlite3 {OLD} 'SELECT name, hex(sealed), created, used_step FROM totp ORDER BY name'"
        )


start_all()
pair = (box, late)  # noqa: F821
box = CarryBox(*pair, "192.168.1.1")
late = CarryBox(*reversed(pair), "192.168.1.2")

with subtest("two boxes on the older store, with an authenticator app each"):
    for machine in pair:
        machine.wait_for_unit("multi-user.target")
    box.claim()
    late.claim()
    for machine in pair:
        machine.fail("systemctl cat losos-login-rqlite.service")

with subtest("an update carries the apps over and leaves the old file"):
    kept = box.old_factors()
    box.update("update")
    box.machine.succeed("systemctl is-active losos-login-rqlite.service")
    box.wait_mark("matus", True)
    box.takes("matus", PASSWORD, box.apps[0])
    box.takes("eva", EVAS, box.apps[1])
    now = box.old_factors()
    assert now == kept, f"the old file changed from {kept} to {now}"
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
    late.update("without-carry")
    late.wait_mark("matus", False)
    late.wait_mark("eva", False)
    alone = late.sign_in("matus", PASSWORD)
    assert late.opens(alone), "the loss this test is about did not happen"
    newer = late.add_app("eva", EVAS)

with subtest("the next update brings the lost app back and keeps the newer one"):
    late.update("update")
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
