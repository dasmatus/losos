# The script of nix/tests/t3code.nix.
import json
import shlex

docker = "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker"
token = "systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -"


def api(method, path, body=None):
    """One call to lososd: the status and the document."""
    data = "" if body is None else f"--data {shlex.quote(json.dumps(body))}"
    out = box.succeed(
        f"curl -sS -w '\\n%{{http_code}}' -X {method} -H \"Authorization: Bearer $({token})\""
        f" -H 'Content-Type: application/json' {data} http://127.0.0.1:8082{path}"
    )
    text, status = out.rstrip("\n").rsplit("\n", 1)
    return int(status), json.loads(text or "null")


def report():
    status, seen = api("GET", "/api/t3code")
    assert status == 200, seen
    return seen


def takes_agents(timeout=3600):
    # QEMU emulates inside an emulated box here, so a boot takes minutes.
    with box.nested("waiting for the machine to take agents"):
        retry(lambda _: (report()["machine"] or {}).get("state") == "ready", timeout)


def console():
    return box.succeed(f"{docker} logs t3code 2>&1")


def volumes():
    return box.succeed(f"{docker} volume ls -q").split()


def switch(name):
    """What an Apply does: the box takes another configuration."""
    base = "/run/booted-system"
    where = f"{base}/specialisation/{name}" if name else base
    box.succeed(f"{where}/bin/switch-to-configuration test >&2", timeout=1800)
    # lososd's unit is up before it has loaded its plugins.
    box.wait_for_open_port(8082)


home.start()
home.wait_for_unit("nginx.service")
home.wait_for_unit("dnsmasq.service")
box.start()
# After the image is loaded, which the machine waits for.
box.wait_for_unit("multi-user.target", timeout=1800)
box.wait_for_open_port(8082, timeout=900)
box.wait_until_succeeds(f"{docker} info >/dev/null", timeout=900)

with subtest("the machine is a container as confined as a rented one"):
    box.wait_until_succeeds(f"{docker} inspect t3code >/dev/null", timeout=900)
    shown = json.loads(box.succeed(f"{docker} inspect t3code"))[0]
    host = shown["HostConfig"]
    assert host["ReadonlyRootfs"] and not host["Privileged"], host
    assert host["CapDrop"] == ["ALL"], host
    given = {name.removeprefix("CAP_") for name in host["CapAdd"]}
    assert given == {"CHOWN", "DAC_OVERRIDE", "KILL", "SETGID", "SETUID"}, host
    assert any(one.startswith("no-new-privileges") for one in host["SecurityOpt"]), host
    assert host["PidsLimit"] == 256 and host["Memory"] == 1536 << 20, host
    assert host["CpuQuota"] == host["CpuPeriod"] == 100000, host
    writable = [one for one in shown["Mounts"] if one["RW"]]
    assert {one["Destination"] for one in writable} <= {"/disk", "/run/machine"}, writable

with subtest("the API says that the machine takes agents, once it does"):
    takes_agents()
    whole = {
        "enabled": True,
        "blocked": None,
        "machine": {"state": "ready", "problem": None},
        "kept": False,
    }
    assert report() == whole, report()
    said = console()
    assert "guest: has its cloud-init" in said and "guest: has its tools" in said, said
    for near in ("192.168.1.1:22", "192.168.1.254:80", "192.168.1.254:443"):
        assert f"guest: {near} is closed" in said, said

with subtest("the machine has the secret the edge can make, and nothing else shows it"):
    given = box.succeed("curl -sSf http://127.0.0.1:22350/user-data")
    lines = [line for line in given.splitlines() if line.startswith("#losos-t3-secret: ")]
    assert given.startswith("#cloud-config\n") and len(lines) == 1, given[:200]
    secret = lines[0].split()[1]
    made = box.succeed("losos-registrar t3code-secret --token-file /etc/edge-token").strip()
    assert secret == made and len(secret) > 20, "the edge would make another secret"
    assert "edge-secret-of-this-box" not in given, "the machine knows the box's token"
    box.fail(f"journalctl --boot --grep={secret}")
    box.fail(f"{docker} inspect t3code | grep {secret}")
    box.fail("runuser -u nobody -- cat /run/losos-docker/mesh/t3code-user-data")

with subtest("QEMU is a user of its own with no powers, and the LAN cannot get in"):
    found = box.succeed("pgrep -f [q]emu-system-x86_64").split()
    lines = {pid: box.succeed(f"tr '\\0' ' ' < /proc/{pid}/cmdline") for pid in found}
    running = [pid for pid, line in lines.items() if line.startswith("qemu-system-x86_64")]
    assert len(running) == 1, lines
    pid = running[0]
    assert lines[pid].count("hostfwd") == 1, lines[pid]
    status = box.succeed(f"cat /proc/{pid}/status")
    fields = dict(line.split(":", 1) for line in status.splitlines() if ":" in line)
    assert int(fields["CapEff"], 16) == 0 and fields["NoNewPrivs"].strip() == "1", status
    assert int(fields["Uid"].split()[0]) >= 800000, status
    profile = box.succeed(f"cat /proc/{pid}/attr/apparmor/current").strip()
    assert profile == "losos-container (enforce)", profile
    home.succeed("ping -c 1 192.168.1.1")
    home.fail("curl -sS --max-time 20 http://192.168.1.1:22350/")

with subtest("the disk cannot be deleted while T3 Code is on"):
    status, said = api("POST", "/api/t3code/remove", {})
    assert status == 409 and "t3code" in volumes(), said

with subtest("with sharing off the machine does not run, and the API says why"):
    switch("alone")
    box.fail("pgrep -f [q]emu-system-x86_64")
    said = console()
    assert "guest: switching off" in said, said
    assert "did not switch off in time" not in said, said
    seen = report()
    assert (seen["blocked"], seen["machine"], seen["kept"]) == ("sharing", None, False), seen
    assert api("POST", "/api/t3code/remove", {})[0] == 409 and "t3code" in volumes()

with subtest("with sharing on again it is back with the same disk"):
    switch("")
    takes_agents()
    assert "guest: boot 2 is up" in console(), console()

with subtest("with T3 Code off the disk stays until the API deletes it"):
    switch("off")
    box.fail("pgrep -f [q]emu-system-x86_64")
    off = {"enabled": False, "blocked": None, "machine": None, "kept": True}
    assert report() == off and "t3code" in volumes(), report()
    status, said = api("POST", "/api/t3code/remove", {})
    assert (status, said) == (200, {"removed": True}), said
    assert "t3code" not in volumes(), volumes()
    assert report() == off | {"kept": False}, report()
