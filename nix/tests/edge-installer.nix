# The edge gateway's installer (nix/edge-installer/), from the stick to the
# gateway's own page.
#
# The real medium boots with no network card at all, extended only with the
# test backdoor. Its installer starts by itself, counts down, and copies the
# system it carries onto the empty disks. Then those disks boot on their own
# and the manage page has to answer. Once as a new PC (UEFI, a TPM chip, two
# disks) and once as an old one (BIOS, no chip, one disk): between them both
# loaders, both ways the volume opens, and a volume over several disks.
#
#   nix build .#checks.x86_64-linux.losos-edge-installer -L
#   nix build .#checks.x86_64-linux.losos-edge-installer-bios -L
{
  pkgs,
  # self.nixosConfigurations.iso-edge-gateway
  iso,
  bios ? false,
}:

let
  testIso =
    (iso.extendModules {
      modules = [
        ({ modulesPath, ... }: { imports = [ (modulesPath + "/testing/test-instrumentation.nix") ]; })
        {
          boot.kernelParams = pkgs.lib.mkAfter [ "loglevel=4" ];
          # Under BIOS nothing draws the installer's panel without the
          # graphics driver, and the emulated card's is not in this initrd.
          boot.initrd.kernelModules = [ "bochs" ];
          # Ten seconds are soon over: wait until the test is watching.
          systemd.services.losos-installer.script = pkgs.lib.mkBefore ''
            until [ -e /run/watched ]; do sleep 1; done
          '';
        }
      ];
    }).config.system.build.isoImage;
in
pkgs.testers.nixosTest {
  name = "losos-edge-installer${pkgs.lib.optionalString bios "-bios"}";
  nodes = { };
  enableOCR = true;
  # Minutes with KVM; an emulated processor copies the system far slower.
  globalTimeout = 4 * 3600;

  testScript = ''
    BIOS = ${if bios then "True" else "False"}
    ISO = "${testIso}/iso/${testIso.isoName}"
    QEMU = "${pkgs.qemu_test}/bin/qemu-system-x86_64"
    SWTPM = "${pkgs.swtpm}/bin/swtpm"
    FIRMWARE = "${pkgs.OVMFFull.firmware}"
    VARIABLES = "${pkgs.OVMFFull.variables}"

    ${builtins.readFile ./edge-installer.py}
  '';
}
