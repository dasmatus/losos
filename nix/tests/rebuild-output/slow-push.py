# A first copy to LosOS Repos that takes long, and an Apply meanwhile.
# Spliced into rebuild-output.nix after damage.py, with its `apply_name`.
#
# A new box's first push carries the whole configuration tree and takes
# minutes on a slow machine. The server here holds the push until it is told
# to go on, so the Apply is certain to come in the middle of it.
MIRROR = "/var/lib/losos/mirror.git"
HOLD = f"""#!/bin/sh
touch {MIRROR}/started
while [ ! -e {MIRROR}/go ]; do sleep 1; done
"""


def sync_state(state):
    def reached(_):
        found = get("/api/config")["sync"]
        print(found)
        return found["state"] == state

    return reached


with subtest("an Apply goes through while the first push runs"):
    box.succeed(f"git init -q --bare {MIRROR}")
    box.succeed(f"cat > {MIRROR}/hooks/pre-receive <<'EOF'\n{HOLD}EOF")
    box.succeed(f"chmod +x {MIRROR}/hooks/pre-receive")
    box.succeed("mkdir -p /run/systemd/system/lososd.service.d")
    box.succeed(
        f"printf '[Service]\\nEnvironment=LOSOS_CONFIG_REMOTE_URL={MIRROR}\\n' "
        "> /run/systemd/system/lososd.service.d/mirror.conf"
    )
    box.succeed("systemctl daemon-reload && systemctl restart lososd")
    box.wait_for_open_port(8082, timeout=1200)
    box.wait_for_file(f"{MIRROR}/started", timeout=600)

    assert sync_state("waiting")(None)
    assert "read as early-losos" in apply_name("early-losos")
    assert sync_state("waiting")(None)
    box.fail(f"test -e {MIRROR}/go")

    box.succeed(f"touch {MIRROR}/go")
    head = box.succeed(f"{GIT} rev-parse HEAD").strip()
    # The commit the push named goes first; the Apply's goes with the next.
    retry(
        lambda _: box.execute(f"git -C {MIRROR} rev-parse master main 2>/dev/null")[1].count(head) > 0,
        timeout_seconds=300,
    )
    retry(sync_state("ok"), timeout_seconds=300)
