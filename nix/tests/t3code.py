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
    assert status == 200 and seen["enabled"] is True, seen
    return seen


def copy(number):
    return next(one for one in report()["machines"] if one["number"] == number)


def reaches(number, state, timeout=3600):
    # QEMU emulates inside an emulated box here, so a boot takes minutes.
    with box.nested(f"waiting for machine {number} to be {state}"):
        retry(lambda _: copy(number)["state"] == state, timeout)
    return copy(number)


def console(number):
    return box.succeed(f"{docker} logs t3code-{number} 2>&1")


def switch(name):
    """What an Apply does: the box takes another configuration."""
    where = f"/run/booted-system/specialisation/{name}/bin/switch-to-configuration"
    box.succeed(f"{where} test >&2", timeout=1800)
    # lososd's unit is up before it has loaded its plugins.
    box.wait_for_open_port(8082)


home.start()
home.wait_for_unit("nginx.service")
home.wait_for_unit("dnsmasq.service")
home.succeed("mkdir -p /srv/approved")
box.start()
# After the image is loaded, which its machines wait for.
box.wait_for_unit("multi-user.target", timeout=1800)
box.wait_for_open_port(8082, timeout=900)
box.wait_until_succeeds(f"{docker} info >/dev/null", timeout=900)

with subtest("each machine is a container of its own, as confined as a rented one"):
    for number in (1, 2):
        box.wait_until_succeeds(f"{docker} inspect t3code-{number} >/dev/null", timeout=900)
        shown = json.loads(box.succeed(f"{docker} inspect t3code-{number}"))[0]
        host = shown["HostConfig"]
        assert shown["Config"]["Labels"]["losos.t3code"] == str(number), shown
        assert host["ReadonlyRootfs"] and not host["Privileged"], host
        assert host["CapDrop"] == ["ALL"], host
        given = {name.removeprefix("CAP_") for name in host["CapAdd"]}
        assert given == {"CHOWN", "DAC_OVERRIDE", "KILL", "SETGID", "SETUID"}, host
        assert any(one.startswith("no-new-privileges") for one in host["SecurityOpt"]), host
        assert host["PidsLimit"] == 256 and host["Memory"] == 1536 << 20, host
        assert host["CpuQuota"] == host["CpuPeriod"] == 100000, host
        assert not host["PortBindings"], host
        writable = [one for one in shown["Mounts"] if one["RW"]]
        assert {one["Destination"] for one in writable} <= {"/disk", "/run/machine"}, writable

with subtest("the API has the code each machine shows on its console"):
    for number in (1, 2):
        seen = reaches(number, "waiting")
        code = f"TCD{number}-TEST"
        url = f"https://accounts.t3.codes/device?user_code={code}"
        assert (seen["code"], seen["url"], seen["problem"]) == (code, url, None), seen
        for given in ("cloud-init", "tools"):
            assert f"guest: has its {given}" in console(number)
    assert report()["blocked"] is None and report()["kept"] == [], report()

with subtest("the code is in Docker's log and nowhere else"):
    box.fail("journalctl --boot | grep -E 'TCD[12]-TEST'")
    box.fail(f"{docker} inspect t3code-1 t3code-2 | grep -E 'TCD[12]-TEST'")

with subtest("QEMU is a user of its own with no powers and no open port"):
    found = box.succeed("pgrep -f [q]emu-system-x86_64").split()
    lines = {pid: box.succeed(f"tr '\\0' ' ' < /proc/{pid}/cmdline") for pid in found}
    running = [pid for pid, line in lines.items() if line.startswith("qemu-system-x86_64")]
    assert len(running) == 2, lines
    for pid in running:
        assert "hostfwd" not in lines[pid], lines[pid]
        status = box.succeed(f"cat /proc/{pid}/status")
        fields = dict(line.split(":", 1) for line in status.splitlines() if ":" in line)
        assert int(fields["CapEff"], 16) == 0 and fields["NoNewPrivs"].strip() == "1", status
        assert int(fields["Uid"].split()[0]) >= 800000, status
        profile = box.succeed(f"cat /proc/{pid}/attr/apparmor/current").strip()
        assert profile == "losos-container (enforce)", profile
    # In the daemon's own network only TCP listens: a guest's name lookup is
    # an unconnected UDP socket there. The box's own network has neither.
    pid = box.succeed("pgrep -u docker-mesh -x dockerd").split()[0]
    for look in (f"nsenter -t {pid} -U -n ss -Hltnp", "ss -Hltunp"):
        listening = box.succeed(look)
        assert "qemu" not in listening, listening

with subtest("a machine whose code was typed in is connected, and the other still waits"):
    home.succeed("touch /srv/approved/t3code-1")
    seen = reaches(1, "ready")
    assert seen["code"] is None and seen["url"] is None, seen
    said = console(1)
    for near in ("192.168.1.1:22", "192.168.1.254:80", "192.168.1.254:443"):
        assert f"guest: {near} is closed" in said, said
    assert copy(2)["state"] == "waiting"

with subtest("the disk of a machine that is set to run cannot be deleted"):
    for number in (1, 2, 3):
        status, said = api("POST", "/api/t3code/remove", {"number": number})
        assert status == 409, said
    box.succeed(f"{docker} volume inspect t3code-1 t3code-2")

with subtest("one machine less: it is switched off cleanly and its disk stays"):
    first = box.succeed(f"{docker} inspect -f '{{{{.Id}}}}' t3code-1")
    switch("fewer")
    box.fail("systemctl is-active losos-t3code-2.service")
    said = console(2)
    assert "guest: switching off" in said, said
    assert "did not switch off in time" not in said, said
    assert box.succeed(f"{docker} inspect -f '{{{{.Id}}}}' t3code-1") == first
    seen = report()
    assert [one["number"] for one in seen["machines"]] == [1], seen
    assert seen["machines"][0]["state"] == "ready" and seen["kept"] == [2], seen
    box.succeed(f"{docker} volume inspect t3code-2")

with subtest("the API deletes a kept disk and no other"):
    status, said = api("POST", "/api/t3code/remove", {"number": 1})
    assert status == 409, said
    status, said = api("POST", "/api/t3code/remove", {"number": 2})
    assert status == 200, said
    volumes = box.succeed(f"{docker} volume ls -q").split()
    assert "t3code-1" in volumes and "t3code-2" not in volumes, volumes
    assert report()["kept"] == [], report()

with subtest("with sharing off no machine runs, and the API says why"):
    switch("alone")
    box.fail("pgrep -f [q]emu-system-x86_64")
    assert "guest: switching off" in console(1), console(1)
    seen = report()
    assert seen["blocked"] == "sharing" and seen["machines"] == [], seen
    box.succeed(f"{docker} volume inspect t3code-1")
    # It is still set to run, so its disk is not one to delete.
    assert seen["kept"] == [] and api("POST", "/api/t3code/remove", {"number": 1})[0] == 409

with subtest("with sharing on again the machine is back and still signed in"):
    home.succeed("rm /srv/approved/t3code-1")
    switch("fewer")
    assert reaches(1, "ready")["code"] is None
    said = console(1)
    assert "guest: boot 2 is up" in said and "Code: " not in said, said
