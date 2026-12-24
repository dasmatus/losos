import json

sock = "/run/losos-docker/mesh/docker.sock"
docker = f"DOCKER_HOST=unix://{sock} docker"
stem = "vm-0123456789ab"


def api(path, body):
    box.succeed(f"cat > /tmp/ask.json <<'EOF'\n{json.dumps(body)}\nEOF")
    return json.loads(
        box.succeed(
            f"curl -sS --fail-with-body --unix-socket {sock} -X POST "
            f"-H 'Content-Type: application/json' -d @/tmp/ask.json http://docker{path}"
        )
    )


def machine(path):
    return box.succeed(f"curl -s -m 30 http://127.0.0.1:{port}{path}").strip()


def boots(count):
    # Swarm calls a task running only once its health check passed, which is
    # what the market's page shows as Running.
    box.wait_until_succeeds(
        f"{docker} service ps {name} -f desired-state=running --format '{{{{.CurrentState}}}}'"
        " | grep -q '^Running'",
        timeout=600,
    )
    well = box.succeed(f"{docker} inspect --format '{{{{.State.Health.Status}}}}' $({docker} ps -q)")
    assert well.strip() == "healthy", well
    # QEMU emulates inside an emulated box here, so a boot takes minutes.
    box.wait_until_succeeds(
        f"{docker} service logs --raw {name} 2>&1 | grep 'guest: boot {count} is up'",
        timeout=3600,
    )
    box.wait_until_succeeds(
        f"curl -s -m 20 http://127.0.0.1:{port}/ | grep -qx 'boot {count}'", timeout=600
    )


home.start()
home.wait_for_unit("nginx.service")
home.wait_for_unit("dnsmasq.service")
box.start()
box.wait_for_unit("multi-user.target")
box.wait_until_succeeds(f"{docker} info >/dev/null", timeout=900)

with subtest("the runner's image is loaded, behind the firewall"):
    box.wait_until_succeeds(f"{docker} image inspect losos.local/machine:1 >/dev/null", timeout=600)
    pid = box.succeed("pgrep -u docker-mesh -x dockerd").split()[0]
    inside = f"nsenter -t {pid} -U -n"
    rules = box.succeed(f"{inside} nft list table inet losos_guests")
    assert "skuid 8006" in rules and "10.0.2.3" in rules, rules

with subtest("a Docker that fails and starts again brings the image's loader back"):
    loader = "losos-machine-image.service"
    first = box.succeed(f"systemctl show -P InvocationID {loader}").strip()
    box.succeed("systemctl kill --kill-whom=main -s KILL losos-docker-mesh.service")
    box.wait_until_succeeds(
        f"systemctl is-active -q {loader} && "
        f'[ "$(systemctl show -P InvocationID {loader})" != "{first}" ]',
        timeout=900,
    )
    box.succeed(f"{docker} image inspect losos.local/machine:1 >/dev/null")
    pid = box.succeed("pgrep -u docker-mesh -x dockerd").split()[0]
    inside = f"nsenter -t {pid} -U -n"

with subtest("a machine boots with its renter's cloud-init"):
    box.succeed(
        f"{docker} info --format '{{{{.Swarm.LocalNodeState}}}}' | grep -qx active || "
        f"{docker} swarm init --listen-addr 0.0.0.0:2377 --advertise-addr 192.168.1.1"
    )
    # As the edge does for an enrolled box (edge/registrar/src/server/hosts.rs).
    box.succeed(f"{docker} node update --label-add losos.appliance=seller-box $({docker} node ls -q)")
    text = "#cloud-config\n# a renter's secret\n"
    import base64

    secret = api("/secrets/create", {"Name": stem, "Data": base64.b64encode(text.encode()).decode()})
    spec = json.load(open(spec_file))
    task = spec["TaskTemplate"]
    container = task["ContainerSpec"]
    container["Secrets"][0]["SecretID"] = secret["ID"]
    told = json.loads(container["Env"][0].removeprefix("LOSOS_MACHINE="))
    port = told["port"]
    told.update(
        source={"http": "https://edge.test/guest.qcow2"},
        memory_mib=256,
        disk_gib=1,
        efi=False,
        emulate=True,
    )
    container["Env"] = [f"LOSOS_MACHINE={json.dumps(told)}", "SSL_CERT_FILE=/ca.pem"]
    box.succeed(f"install -Dm644 {ca} /var/lib/test/ca.pem")
    container["Mounts"] = [m for m in container["Mounts"] if m["Source" if "Source" in m else "Type"] != "/dev/kvm"]
    container["Mounts"].append(
        {"Type": "bind", "Source": "/var/lib/test/ca.pem", "Target": "/ca.pem", "ReadOnly": True}
    )
    task["Resources"]["Limits"]["MemoryBytes"] = 1 << 30
    task["Resources"]["Reservations"]["MemoryBytes"] = 256 << 20
    api("/services/create", spec)
    name = spec["Name"]
    boots(1)
    assert machine("/user-data") == text.strip()
    shown = box.succeed(f"{docker} service inspect {name}")
    assert "a renter's secret" not in shown

with subtest("the home network does not reach its port"):
    home.fail(f"curl -s -m 5 http://192.168.1.1:{port}/")

with subtest("the guest reaches the internet and nothing nearer"):
    home.succeed("curl -sf http://192.168.1.254/ && curl -sf http://203.0.113.5/")
    assert machine("/cgi-bin/reach?203.0.113.5:80") == "open"
    assert machine("/cgi-bin/reach?internet.test:80") == "open"
    for near in (
        "192.168.1.254:53",
        "192.168.1.254:80",
        "192.168.1.254:443",
        "192.168.1.1:2377",
        "10.0.2.2:2377",
        f"10.0.2.2:{port}",
        "10.0.3.2:2377",
        f"10.0.3.2:{port}",
    ):
        assert machine(f"/cgi-bin/reach?{near}") == "closed", near

with subtest("a public address of the box is no way to another machine"):
    # The box gets it while the guest runs. Its port answers there to
    # anything else in the daemon's namespace.
    box.succeed("ip address add 198.51.100.7/24 dev eth1")
    box.wait_until_succeeds(
        f"{inside} nft list set inet losos_guests box4 | grep -q 198.51.100.0/24", timeout=60
    )
    box.succeed(f"{inside} curl -s -m 30 http://198.51.100.7:{port}/ | grep -qx 'boot 1'")
    assert machine(f"/cgi-bin/reach?198.51.100.7:{port}") == "closed"
    assert machine("/cgi-bin/reach?203.0.113.5:80") == "open"

with subtest("what a guest has open to an address ends once the box has it"):
    # As the guests' user: connect, wait for the word, then ask for the page.
    ask = (
        "exec 3<>/dev/tcp/203.0.113.5/80; touch /tmp/open; "
        "until [ -e /tmp/go ]; do sleep 0.2; done; "
        "printf 'GET / HTTP/1.0\\r\\n\\r\\n' >&3; timeout 10 cat <&3 || true"
    )
    guest = f"nsenter -t {pid} -U -n -S 8006 -G 8006"
    theirs = "inet losos_guests box4 '{ 203.0.113.5 }'"
    for fenced in (False, True):
        box.succeed("rm -f /tmp/open /tmp/go /tmp/said")
        box.succeed(f'{guest} bash -c "{ask}" >/tmp/said 2>&1 &')
        box.wait_until_succeeds("test -e /tmp/open", timeout=60)
        if fenced:
            box.succeed(f"{inside} nft add element {theirs}")
        box.succeed("touch /tmp/go")
        box.sleep(12)
        assert ("hello" in box.succeed("cat /tmp/said")) != fenced
    box.succeed(f"{inside} nft delete element {theirs}")

with subtest("QEMU is a user of its own with no powers"):
    qemu = box.succeed("pgrep -f [q]emu-system-x86_64 | tail -1").strip()
    status = box.succeed(f"cat /proc/{qemu}/status")
    fields = dict(line.split(":", 1) for line in status.splitlines() if ":" in line)
    assert int(fields["CapEff"], 16) == 0 and fields["NoNewPrivs"].strip() == "1", status
    assert int(fields["Uid"].split()[0]) >= 800000, status
    profile = box.succeed(f"cat /proc/{qemu}/attr/apparmor/current").strip()
    assert profile == "losos-container (enforce)", profile

with subtest("a lapse switches it off cleanly, and a renewal finds its disk"):
    # Swarm removes the container with its log, so follow it from outside.
    box.succeed(
        f"systemd-run --setenv=DOCKER_HOST=unix://{sock} -p StandardOutput=file:/tmp/guest.log "
        f"-p StandardError=inherit $(command -v docker) logs --follow $({docker} ps -q)"
    )
    box.wait_until_succeeds("grep 'guest: boot 1 is up' /tmp/guest.log")
    box.succeed(f"{docker} service scale --detach {name}=0")
    box.wait_until_fails("pgrep -f [q]emu-system-x86_64", timeout=200)
    logs = box.succeed("cat /tmp/guest.log")
    assert "guest: switching off" in logs, logs
    assert "did not switch off in time" not in logs, logs
    box.succeed(f"{docker} volume inspect {name}")
    box.succeed(f"{docker} service scale --detach {name}=1")
    boots(2)

with subtest("an image that is no disk gets three tries and leaves nothing behind"):
    box.succeed(f"{docker} service rm {name}")
    box.wait_until_succeeds(f"{docker} volume rm {name}", timeout=300)
    broken = f"{name}-broken"
    spec["Name"] = broken
    told["source"] = {"http": "https://edge.test/broken.gz"}
    container["Env"][0] = f"LOSOS_MACHINE={json.dumps(told)}"
    for mount in container["Mounts"]:
        if mount.get("Source") == name:
            mount["Source"] = broken
    api("/services/create", spec)
    said = f"{docker} service logs --raw {broken} 2>&1"
    box.wait_until_succeeds(f"{said} | grep 'in 3 tries, so it is not tried again'", timeout=900)
    assert box.succeed(f"{said} | grep -c 'fetching the machine'").strip() == "3"
    kept = box.succeed(f"ls $({docker} volume inspect -f '{{{{.Mountpoint}}}}' {broken})")
    assert kept.split() == ["tries"], kept
