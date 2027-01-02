import os
import shutil
import subprocess
import tempfile
import time
import urllib.request

# Not the working folder: that is the test's output, which would keep the disks.
scratch = tempfile.TemporaryDirectory()
work = scratch.name
disks = [os.path.join(work, f"disk{n}.raw") for n in range(1 if BIOS else 2)]
for disk in disks:
    with open(disk, "wb") as f:
        f.truncate(16 << 30)
chip = os.path.join(work, "chip")
variables = os.path.join(work, "variables.fd")
if not BIOS:
    os.mkdir(chip)
    shutil.copyfile(VARIABLES, variables)
    os.chmod(variables, 0o644)


def pc(name, extra):
    """The PC under test: 512 MB, the same disks, chip and firmware at every start."""
    cmd = f"{QEMU} -m 512 -smp 4 -machine q35,smm=on,accel=kvm:tcg -cpu max {extra}"
    for n, disk in enumerate(disks):
        cmd += f" -drive if=none,id=d{n},format=raw,cache=unsafe,file={disk}"
        cmd += f" -device virtio-blk-pci,drive=d{n},bootindex={n + 1}"
    if not BIOS:
        sock = os.path.join(work, f"{name}-tpm.sock")
        subprocess.Popen(
            [SWTPM, "socket", "--tpm2", "--tpmstate", f"dir={chip}",
             "--ctrl", f"type=unixio,path={sock}", "--terminate"]
        )
        while not os.path.exists(sock):
            time.sleep(0.2)
        cmd += (
            f" -chardev socket,id=chip,path={sock} -tpmdev emulator,id=tpm0,chardev=chip"
            " -device tpm-crb,tpmdev=tpm0 -global driver=cfi.pflash01,property=secure,value=on"
            f" -drive if=pflash,format=raw,unit=0,readonly=on,file={FIRMWARE}"
            f" -drive if=pflash,format=raw,unit=1,file={variables}"
        )
    return create_machine(cmd, name=name)


with subtest("the medium starts its installer by itself and counts down"):
    medium = pc(
        "medium",
        f"-nic none -drive if=none,id=stick,format=raw,readonly=on,file={ISO}"
        " -device qemu-xhci -device usb-storage,drive=stick,bootindex=0",
    )
    medium.start()
    medium.succeed("touch /run/watched")
    # The raw screen: a BIOS console is 80 columns wide and breaks the line.
    medium.wait_until_succeeds("grep -aq 'in 10 s; press any key to cancel' /dev/vcs2", timeout=1800)
    # The splash fades the panel in.
    time.sleep(6)
    medium.screenshot("countdown")
    medium.succeed("ss -Hltn > /run/open && ! grep ':22 ' /run/open")

with subtest("it copies the system it carries, with no network"):
    medium.wait_until_succeeds("pgrep -f [n]ixos-install", timeout=1800)
    medium.screenshot("progress")
    # The profile's link comes before the boot loader, so wait for both.
    medium.wait_until_succeeds(
        "test -L /mnt/nix/var/nix/profiles/system && ! pgrep -f [n]ixos-install", timeout=7200
    )
    print(medium.get_tty_text("2"))
    medium.wait_for_text("gateway is installed", timeout=600)
    medium.screenshot("done")

with subtest("the disks are encrypted, and the key is where this PC wants it"):
    medium.succeed("findmnt -no SOURCE /mnt | grep -qx /dev/mapper/persist")
    dump = medium.succeed("cryptsetup luksDump /dev/persist-vg/persist")
    assert ("systemd-tpm2" in dump) is not BIOS, dump
    volumes = medium.succeed("pvs --noheadings -o pv_name").split()
    assert len(volumes) == len(disks), volumes

with subtest("a key ends the installer and restarts the PC"):
    medium.send_key("ret")
    medium.wait_for_shutdown()

with subtest("the disks boot, and the gateway's page answers"):
    gateway = pc(
        "gateway",
        "-netdev user,id=lan,net=192.168.77.0/24,hostfwd=tcp:127.0.0.1:18443-:8443"
        " -device virtio-net-pci,netdev=lan",
    )
    gateway.start()
    deadline = time.monotonic() + 3600
    page = ""
    while "<html" not in page.lower():
        try:
            with urllib.request.urlopen("http://127.0.0.1:18443/manage/", timeout=20) as r:
                page = r.read().decode(errors="replace")
        except OSError as e:
            assert time.monotonic() < deadline, f"no manage page within an hour: {e}"
            time.sleep(10)

with subtest("its screen says where the page is, and gives the setup code"):
    gateway.wait_for_text("The page asks for this code", timeout=600)
    gateway.screenshot("gateway")
    gateway.crash()
