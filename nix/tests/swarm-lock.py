# The script of nix/tests/swarm-lock.nix: a Swarm is locked at rest, opened
# after a restart, a crash and a reboot, and left when its key is gone.
# `image` (the test image's tarball) is set by the Nix file.
import json
import os
import re
import signal
import time

docker = "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker"
sealed = "/etc/credstore.encrypted/swarm-unlock-key"
opened = f"systemd-creds --name=swarm-unlock-key decrypt {sealed} -"


def state():
    return box.execute(f"{docker} info --format '{{{{.Swarm.LocalNodeState}}}}'")[1].strip()


def reaches(wanted):
    box.wait_until_succeeds(
        f"{docker} info --format '{{{{.Swarm.LocalNodeState}}}}' | grep -qx {wanted}", 300
    )


def api(method, path, body=None):
    data = f"--json '{json.dumps(body)}'" if body is not None else ""
    out = box.succeed(
        f"curl -fsS -X {method} -H \"Authorization: Bearer $({spare})\" {data}"
        f" http://127.0.0.1:8082{path}"
    )
    return json.loads(out)


def key():
    return box.succeed(f"{docker} swarm unlock-key -q").strip()


def key_is_sealed():
    box.wait_until_succeeds(
        f'made="$({docker} swarm unlock-key -q)" && test -n "$made" && test "$({opened})" = "$made"',
        120,
    )


def back_with_its_service():
    reaches("active")
    box.wait_until_succeeds("curl -fsS http://127.0.0.1:18080/ | grep -qx still-here", 300)
    services = box.succeed(f"{docker} service ls --format '{{{{.Name}}}}'").split()
    assert services == ["web"], services


def tpm_helper_runs():
    """Whether what is left of the last start script still runs."""
    for entry in os.listdir("/proc"):
        try:
            line = open(f"/proc/{entry}/cmdline", "rb").read()
        except OSError:
            continue
        if entry != str(os.getpid()) and re.search(rb"swtpm_ioctl|bin/run-[^/\0]*-vm", line):
            return True
    return False


def power_cycle():
    """The start script leaves a helper that stops the TPM once QEMU is gone.
    A late one stops the next start's TPM, so it has to end first."""
    box.shutdown()
    deadline = time.monotonic() + 120
    while tpm_helper_runs():
        assert time.monotonic() < deadline, "the last start's TPM helper still runs"
        time.sleep(1)
    pidfile = box.state_dir / f"{box.name}-swtpm" / "pid"
    if pidfile.exists():
        pid = int(pidfile.read_text().strip())
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        while os.path.exists(f"/proc/{pid}"):
            time.sleep(1)
    box.start()


spare = "systemd-creds --name=admin-token decrypt /etc/credstore.encrypted/admin-token -"

box.start()
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)

with subtest("a new Swarm gets autolock and its key is sealed to the chip"):
    assert not box.execute(f"test -e {sealed}")[0] == 0, "a key before there is a Swarm"
    box.fail("systemctl is-active losos-docker-mesh")
    assert api("POST", "/api/swarm/init", {})["state"] == "manager"
    key_is_sealed()
    assert key().startswith("SWMKEY-1-")
    box.succeed("grep -qx tpm2 /run/losos-credentials/key")
    row = [c for c in api("GET", "/api/credentials")["credentials"] if c["name"] == "swarm-unlock-key"][0]
    assert row["set"] and row["sealedWith"] == "tpm2" and not row["rotate"], row
    assert key() not in json.dumps(row)

with subtest("the key is in no file on the disk"):
    # The control first: a grep that cannot run finds nothing either.
    box.succeed("echo needle-in-var > /var/lib/needle", "grep -rqsF needle-in-var /var/lib")
    box.succeed("rm /var/lib/needle")
    found = box.execute(f"grep -rlsF -e '{key()}' /var /etc | head")[1]
    assert found == "", found
    box.fail(f"journalctl -o cat | grep -F -e '{key()}'")

with subtest("a service runs in the Swarm"):
    box.succeed(f"{docker} load -i {image}")
    box.succeed(f"{docker} service create --detach --no-resolve-image --name web --network host tiny:1")
    back_with_its_service()

with subtest("without lososd a restarted daemon stays locked"):
    box.succeed("systemctl stop lososd", "systemctl restart losos-docker-mesh")
    reaches("locked")
    said = box.fail(f"{docker} service ls 2>&1")
    assert "locked" in said, said

with subtest("lososd opens it, and the service is still there"):
    box.succeed("systemctl start lososd")
    back_with_its_service()
    box.succeed("journalctl -u lososd -o cat | grep -q 'swarm lock: unlocked the Swarm'")

with subtest("a daemon that is killed is opened again"):
    before = box.succeed("systemctl show -P NRestarts losos-docker-mesh").strip()
    box.succeed("systemctl kill -s KILL losos-docker-mesh")
    box.wait_until_succeeds(
        f'test "$(systemctl show -P NRestarts losos-docker-mesh)" -gt {before}', 120
    )
    back_with_its_service()

with subtest("a box that reboots opens it by itself"):
    old = key()
    power_cycle()
    back_with_its_service()
    assert key() == old

with subtest("with the key gone the box says so, and its owner can start over"):
    box.succeed("systemctl stop lososd", f"rm {sealed}", "systemctl restart losos-docker-mesh")
    reaches("locked")
    box.succeed("systemctl start lososd")
    box.wait_until_succeeds("journalctl -u lososd -o cat | grep -q 'no key on this box opens it'", 120)
    box.wait_for_open_port(8082)
    assert state() == "locked"
    assert api("GET", "/api/swarm")["state"] == "locked"
    assert api("POST", "/api/swarm/leave", {})["state"] == "alone"
    assert api("POST", "/api/swarm/init", {})["state"] == "manager"
    key_is_sealed()
    assert key() != old
