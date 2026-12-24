# The installer ISO as a file on a Ventoy stick (modules/ventoy.nix).
#
# Ventoy's own release writes the stick (./ventoy/stick.nix) and the real ISO,
# extended only with the test backdoor, is copied onto it in pieces. The stick
# then starts under OVMF and under SeaBIOS, beside one blank disk. In both:
#
#   1. Ventoy starts the ISO and the medium reaches its installer;
#   2. under UEFI, where Ventoy cannot patch the initrd, stage 1 found the ISO
#      by itself and still checked it against the signed hash;
#   3. the installer picks the blank disk and never the stick. QEMU's USB
#      stick says it is not removable, as USB SSDs do, so only the stick being
#      in use protects it.
{ pkgs, self }:

let
  inherit (pkgs) lib;

  iso =
    (self.nixosConfigurations.iso.extendModules {
      modules = [
        ({ modulesPath, ... }: { imports = [ (modulesPath + "/testing/test-instrumentation.nix") ]; })
        {
          # loglevel=7, the instrumentation's, buries the screen in messages.
          boot.kernelParams = lib.mkAfter [ "loglevel=4" ];
          # The test asks the installer itself; nothing may wipe the disk.
          losos.installer.autorun = lib.mkForce false;
          environment.systemPackages = [ pkgs.e2fsprogs ]; # filefrag
        }
      ];
    }).config.system.build.isoImage;

  stick = import ./ventoy/stick.nix { inherit pkgs iso; };
  ovmf = pkgs.OVMFFull;
  qemu = pkgs.qemu_test;
in
pkgs.testers.nixosTest {
  name = "losos-ventoy";

  nodes = { };

  testScript = ''
    import json
    import os
    import shutil
    import subprocess
    import time


    def ventoy(name, *firmware):
        """A machine with the Ventoy stick in it and one blank disk."""
        stick, blank = (os.path.join(os.getcwd(), f"{name}-{d}.qcow2") for d in ("stick", "blank"))
        create = ["${qemu}/bin/qemu-img", "create", "-q", "-f", "qcow2"]
        subprocess.check_call([*create, "-F", "qcow2", "-b", "${stick}/stick.qcow2", stick])
        subprocess.check_call([*create, blank, "40G"])
        return create_machine(
            "${qemu}/bin/qemu-system-x86_64 -m 3072 -smp 2 -machine q35,accel=kvm:tcg -cpu max"
            f" {' '.join(firmware)} -vga virtio"
            f" -drive if=none,id=stick,format=qcow2,file={stick}"
            " -device qemu-xhci -device usb-storage,drive=stick,bootindex=0"
            f" -drive if=virtio,format=qcow2,file={blank}",
            name=name,
        )


    def boot(m):
        """Ventoy starts its only ISO by itself after ten seconds, then asks
        how. Enter takes the first answer, "Boot in normal mode"."""
        m.start()
        for _ in range(12):
            time.sleep(10)
            m.send_key("ret")
        m.wait_for_unit("multi-user.target")


    def leaves_the_stick_alone(m):
        m.succeed("test $(cat /sys/block/sda/removable) = 0")
        print(m.succeed("lsblk"))
        disks = json.loads(m.succeed("lsblk --json -o NAME,LABEL"))["blockdevices"]
        labels = {c["label"]: d["name"] for d in disks for c in d.get("children", [])}
        assert labels["Ventoy"] == "sda", labels
        m.succeed("losos-install --emit-target /tmp/target.nix >&2")
        target = m.succeed("cat /tmp/target.nix")
        assert 'losos.targetDrives = [ "/dev/vda" ];' in target, target


    vars_file = os.path.join(os.getcwd(), "vars.fd")
    shutil.copyfile("${ovmf.variables}", vars_file)
    os.chmod(vars_file, 0o644)

    with subtest("under UEFI stage 1 finds the ISO on the stick"):
        m = ventoy(
            "uefi",
            "-drive if=pflash,format=raw,unit=0,readonly=on,file=${ovmf.firmware}",
            f"-drive if=pflash,format=raw,unit=1,file={vars_file}",
        )
        boot(m)
        m.succeed("journalctl -b -u losos-ventoy | grep 'found the installer on the Ventoy stick'")
        m.succeed("journalctl -b -u losos-verify-medium | grep 'matches the signed hash'")

    with subtest("under UEFI the ISO lay in pieces, and the stick is left alone"):
        m.succeed("test $(filefrag /run/losos-ventoy/*.iso | grep -o '[0-9]* extents' | cut -d' ' -f1) -gt 1")
        leaves_the_stick_alone(m)
        m.crash()

    with subtest("under BIOS Ventoy's hook starts it, and the stick is left alone"):
        m = ventoy("bios")
        boot(m)
        leaves_the_stick_alone(m)
        m.crash()
  '';
}
