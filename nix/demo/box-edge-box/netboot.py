# The script of netboot.nix, after hooks.py. `qemu`, `ovmf` and `ovmf_vars` are
# set by the Nix file.
import hashlib
import shlex
import shutil

FRESH = "52:54:00:aa:00:01"
OLD = "52:54:00:aa:00:02"
PAGES = ["/manage/new-pcs"]


def pc(name, mac, disk, *firmware):
    """A PC with one disk that looks to the network first, then to the disk."""
    return create_machine(
        f"{qemu}/qemu-system-x86_64 -m 3072 -smp 2 -machine q35,accel=kvm:tcg -cpu max"
        f" {' '.join(firmware)} -vga std"
        f' -netdev vde,id=lan,sock="$QEMU_VDE_SOCKET_77"'
        f" -device virtio-net-pci,netdev=lan,mac={mac},bootindex=0"
        f" -drive if=none,id=disk,format=raw,file={disk}"
        " -device virtio-blk-pci,drive=disk,bootindex=1",
        name=name,
    )


def disk(name, start=b""):
    path = os.path.join(os.getcwd(), f"{name}.raw")
    with open(path, "wb") as file:
        file.write(start)
        file.truncate(20 * 1024**3)
    return path


def old_system():
    """A boot sector that writes OLD-SYSTEM to the serial port, then stops."""
    code = bytes.fromhex("31c08ed8" "be187c" "ac" "84c0" "7406" "baf803" "ee" "ebf5" "f4" "ebfd")
    code = code.ljust(0x18, b"\x90") + b"OLD-SYSTEM\r\n\0"
    return code.ljust(510, b"\0") + b"\x55\xaa"


def manage(path="", body=None, method=None):
    method = method or ("GET" if body is None else "POST")
    data = "" if body is None else f"-H 'Content-Type: application/json' -d {shlex.quote(json.dumps(body))}"
    said = edge.succeed(
        f"curl -sf -X {method} -H \"Authorization: Bearer $(cat /var/lib/losos-registrar/manage-key)\""
        f" {data} http://127.0.0.1:8443/manage/api/netboot{path}"
    )
    return json.loads(said)


def row(mac):
    return next((pc for pc in manage()["pcs"] if pc["mac"] == mac), {})


def wait_row(mac, timeout=1800, **wanted):
    def there(_):
        now = row(mac)
        return all(now.get(key) == value for key, value in wanted.items())

    with edge.nested(f"{mac} to be {wanted}"):
        try:
            retry(there, timeout_seconds=timeout)
        except Exception:
            print(manage())
            print(edge.execute("journalctl -o cat -u losos-netboot-responder -u losos-registrar | tail -60")[1])
            raise


def digest(path):
    with open(path, "rb") as file:
        return hashlib.sha256(file.read(64 * 1024**2)).hexdigest()


def installs_with_the_settings(machine):
    boot(machine)
    work = "/tmp/losos-flake"
    for wait in (
        f"grep -qs 'cloud.enable = false' {work}/modules/overrides.nix",
        f"test -s {work}/modules/install-target.nix",
    ):
        try:
            machine.wait_until_succeeds(wait, timeout=300)
        except Exception:
            print(machine.execute("cat /run/losos-install/output.log; journalctl -b -o cat -u 'losos-*' | tail -40")[1])
            raise
    laid = machine.succeed(f"cat {work}/modules/overrides.nix {work}/modules/install-target.nix")
    print(laid)
    assert "losos.sharingLocally = true;" in laid
    assert 'trustedKeys = [ "ed25519:' in laid
    assert '"boxa"' not in laid and '"boxb"' not in laid, "the new box took an old one's name"


for node in (router, edge, boxa, boxb):
    node.start()
for node in (router, edge, boxa, boxb):
    boot(node)
edge.wait_for_unit("losos-registrar.service")
edge.wait_until_succeeds("test -s /var/lib/losos-registrar/manage-key")
edge.forward_port(host_port=18443, guest_port=8443)
note("edge.key", edge.succeed("cat /var/lib/losos-registrar/manage-key").strip())
note("edge.port", "18443")

old_disk = disk("old", old_system())
untouched = digest(old_disk)

with subtest("with the switch off, a PC starts its own disk"):
    assert manage()["available"] and not manage()["open"]
    edge.fail("systemctl is-active losos-netboot-responder.service")
    m = pc("off", OLD, old_disk)
    m.start()
    m.wait_for_console_text("OLD-SYSTEM", timeout=600)
    m.crash()
    assert manage()["pcs"] == []
event("1", "New PCs are off: nothing on the network answers a PC that asks to boot from it.", pages=PAGES)

with subtest("the DISCOVER brings the boxes' offers"):
    for box in (boxa, boxb):
        box.wait_for_unit("losos-netboot-offer.socket")
        box.wait_until_succeeds("cat /run/losos/swarm-gateway.env /run/losos/edge-path.env | grep -q 'URL=http://edge.local'", timeout=900)
    manage(body={"open": True})
    try:
        retry(lambda _: sorted(box["name"] for box in manage()["boxes"] if box["state"] == "ready") == ["boxa", "boxb"], timeout_seconds=600)
    except Exception:
        print(boxa.execute("journalctl -o cat -u losos-netboot-offer -u lososd | tail -60")[1])
        print(manage())
        raise
    edge.wait_for_unit("losos-netboot-responder.service")
event("2", "New PCs are on: the edge asked the network, and both boxes have the image ready.", pages=PAGES)

with subtest("a PC with an empty disk installs with nobody there"):
    vars_file = os.path.join(os.getcwd(), "vars.fd")
    shutil.copyfile(ovmf_vars, vars_file)
    os.chmod(vars_file, 0o644)
    fresh = pc(
        "fresh",
        FRESH,
        disk("fresh"),
        f"-drive if=pflash,format=raw,unit=0,readonly=on,file={ovmf}",
        f"-drive if=pflash,format=raw,unit=1,file={vars_file}",
    )
    fresh.start()
    wait_row(FRESH, state="done", used=False)
    assert row(FRESH)["from"] in ("boxa", "boxb"), row(FRESH)
    installs_with_the_settings(fresh)
    fresh.crash()
event("3", "A PC with empty disks was plugged in and switched on. It installs itself with a box's settings.", pages=PAGES)

with subtest("its next network boot goes to its own disk"):
    fresh.start()
    fresh.wait_for_console_text("starting from this PC's own disk", timeout=900)
    fresh.crash()

with subtest("a PC with a system on its disk waits, and keeps it"):
    old = pc("old", OLD, old_disk)
    old.start(allow_reboot=True)
    wait_row(OLD, state="waiting", used=True)
    event("4", "A PC with something on its disk waits until it is accepted.", pages=PAGES)
    old.wait_for_console_text("OLD-SYSTEM", timeout=1200)
    assert digest(old_disk) == untouched, "the disk changed"
    old.crash()

with subtest("accepted, it installs too"):
    manage(f"/pcs/{OLD}", {"from": "boxa"})
    old.start()
    wait_row(OLD, state="done")
    installs_with_the_settings(old)
    old.crash()
event("5", "Accepted, the second PC installs too.", pages=PAGES)
