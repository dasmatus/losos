# The steps of nix/tests/login-import.nix, after nix/tests/login-box.py.
DATABASE = "/var/lib/authelia-losos/db.sqlite3"
STATE = "/var/lib/losos-login"

start_all()
laptop.wait_for_unit("multi-user.target")  # noqa: F821
box = Box(box, laptop, "192.168.1.1")  # noqa: F821

with subtest("a box with an authenticator app, kept by Authelia alone"):
    box.machine.wait_for_unit("multi-user.target")
    box.claim()
    box.machine.succeed(f"systemctl stop {UNITS}", f"rm -rf {RQLITE}")
    key = "systemd-creds decrypt --name=authelia-storage /etc/credstore.encrypted/authelia-storage -"
    box.machine.succeed(
        "install -d -m 0700 -o 990 /var/lib/authelia-losos",
        f"{key} | python3 /etc/make-authelia.py {DATABASE} matus {box.apps[0]}",
        f"chown 990 {DATABASE}",
    )
    before = box.machine.succeed(f"sha256sum {DATABASE}")

with subtest("LosOS Login may read the people file Authelia's group had"):
    # lososd gives the file to LosOS Login too, but only when it writes it.
    box.machine.succeed(
        "systemctl stop lososd.service",
        f"chgrp 990 {PEOPLE}",
        "systemctl start losos-identity-setup.service",
        f"runuser -u losos-login -- cat {PEOPLE} >/dev/null",
        "systemctl start lososd.service",
    )

with subtest("the app comes over and is asked for"):
    box.start()
    box.machine.succeed(f"test -e {STATE}/imported")
    report = json.loads(box.machine.succeed(f"cat {STATE}/import.json"))
    assert report["apps"]["carried"] == 1, report
    # The step of the import counts as used.
    used_steps[box.apps[0]] = int(box.machine.succeed("date +%s")) // 30
    box.takes("matus", PASSWORD, box.apps[0])

with subtest("the database is as it was, and nothing is left over"):
    assert box.machine.succeed(f"sha256sum {DATABASE}") == before
    box.machine.fail("test -e /run/losos-login-import")
    box.machine.fail(f"find {STATE} ! -user losos-login | grep .")
