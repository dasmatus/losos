# nixos-test-vms config for the installer on the medium's boot screen
# (modules/installer.nix, modules/splash.nix, backend/installer-core/src/screen).
#
# Booting the stick runs the installer on tty1. Where the boot screen draws,
# the installer runs under it and its panel is the installer's screen: a
# countdown that a key cancels, the steps, and how it ended. Nothing is asked: the box gets the firmware that
# started the stick, and with a TPM2 chip its disk key is sealed to that. Where
# the boot screen does not draw, tty1 shows the same in text. Both are wiring
# facts (who owns tty1, who reads the keyboard, what is left on the screen
# afterwards) that only a booted machine shows.
#
# The installer runs through its --disko-script seam, as in nix/tests/install.nix,
# with a script that holds until the test lets it go, so the running step
# stays on the screen long enough to read.
{
  pkgs,
  # losos-project/common: its disko layout and branding.
  common,
}:

let
  mode = "${pkgs.kbd}/bin/kbdinfo -C /dev/tty1 getmode";

  medium =
    { config, pkgs, ... }:
    let
      lososPkgs = import ../packages.nix { inherit pkgs; };
    in
    {
      imports = [
        common.nixosModules.disko
        ../../modules/options.nix
        ../../modules/disko.nix
        ../../modules/installer.nix
        common.nixosModules.branding
        ../../modules/branding.nix
        ../../modules/splash.nix
      ];
      losos.installer.package = lososPkgs.losos-ctl;
      losos.installer.autorun = true;
      losos.targetDrives = [ "/dev/vdb" ];
      losos.tpm.enable = false;
      losos.bios = true;
      disko.enableConfig = false;
      services.lvm.enable = true;

      environment.etc."losos/disko-script".source = pkgs.writeShellScript "disko-held" ''
        echo "tty2-live-log-test: disko script started"
        while [ ! -e /run/losos-go ]; do sleep 1; done
        exec ${config.system.build.diskoScript}
      '';
      systemd.services.losos-installer.scriptArgs = "--disko-script /etc/losos/disko-script --drives /dev/vdb";

      virtualisation = {
        memorySize = 2048;
        # Plymouth draws in software; see nix/tests/console.nix.
        cores = 2;
        emptyDiskImages = [ 2048 ];
      };
    };
in
pkgs.testers.nixosTest {
  name = "losos-installer-screen";
  enableOCR = true;

  # The graphics driver in stage 1, as a UEFI machine's firmware
  # framebuffer is: the installer runs under the splash.
  nodes.splash = {
    imports = [ medium ];
    boot.initrd.kernelModules = [ "bochs" ];
  };

  # A TPM2 chip in the machine: the disk key goes to the chip.
  nodes.chip = {
    imports = [ medium ];
    boot.initrd.kernelModules = [ "bochs" ];
    virtualisation.tpm.enable = true;
  };

  # The splash off: the installer runs in text on tty1.
  nodes.text = {
    imports = [ medium ];
    losos.splash.enable = false;
  };

  testScript = ''
    splash.start()

    with subtest("the installer owns tty1, under the splash"):
        splash.wait_for_console_text("Started The LosOS installer on tty1")
        splash.wait_for_unit("losos-installer.service")
        splash.fail("systemctl is-active getty@tty1.service")
        splash.succeed("plymouth --ping")
        splash.succeed("${mode} | grep -qx graphics")

    with subtest("it starts by itself, for the firmware that started the stick"):
        # tty2, the log, names each choice the installer made, and why.
        splash.wait_until_tty_matches("2", "firmware: BIOS .the firmware that started this medium")

    with subtest("it counts down, naming the disk, and goes on with no answer"):
        splash.wait_until_tty_matches("2", "erasing /dev/vdb in 10 s; press any key to cancel")
        splash.sleep(2)
        splash.screenshot("countdown")

    with subtest("the steps, with the running one marked"):
        splash.wait_for_text("Erasing and encrypting")
        splash.wait_for_text("Secure Boot")
        splash.screenshot("progress")
        # The long-running script keeps a PTY on tty1 and mirrors its output
        # to tty2 without replacing the main progress panel.
        splash.wait_until_tty_matches("2", "tty2-live-log-test")
        splash.succeed("touch /run/losos-go")

    with subtest("how it ended, and the log and a shell after a key"):
        splash.wait_for_text("The disks are ready")
        splash.wait_for_text("TPM chip holds")
        splash.screenshot("finished")
        splash.succeed("vgs persist-vg")
        splash.send_key("ret")
        splash.wait_until_fails("plymouth --ping")
        splash.succeed("${mode} | grep -qx text")
        splash.wait_until_tty_matches("1", "format\\+mount complete")
        splash.wait_until_tty_matches("1", "This is a root shell")
        splash.screenshot("log")

    with subtest("a refused choice says why on the panel"):
        # A medium made for UEFI, on a machine that booted it in BIOS mode.
        splash.succeed("systemctl set-environment LOSOS_FIRMWARE=uefi")
        splash.succeed("systemctl restart plymouth-start.service")
        splash.succeed("systemctl restart losos-installer.service")
        splash.wait_for_text("The install failed")
        splash.wait_for_text("UEFI")
        splash.screenshot("failed")
        splash.send_key("ret")
        splash.wait_until_fails("plymouth --ping")

    with subtest("a key cancels the countdown, and nothing is erased"):
        splash.succeed("systemctl unset-environment LOSOS_FIRMWARE")
        before = splash.succeed("vgs --noheadings -o vg_uuid persist-vg")
        splash.succeed("systemctl restart plymouth-start.service")
        splash.succeed("systemctl restart losos-installer.service")
        splash.wait_until_tty_matches("2", "erasing /dev/vdb in 10 s")
        # A key pressed before the watch listens is dropped: press again.
        for _ in range(4):
            splash.send_key("spc")
            splash.sleep(2)
            if "nothing was erased" in splash.get_tty_text("2"):
                break
        splash.wait_until_tty_matches("2", "cancelled; nothing was erased")
        splash.wait_for_text("Nothing was erased")
        splash.screenshot("cancelled")
        assert "disko script started" not in splash.get_tty_text("2")
        assert splash.succeed("vgs --noheadings -o vg_uuid persist-vg") == before
        splash.send_key("ret")
        splash.wait_for_shutdown()

    with subtest("without the splash, the same on tty1 in text"):
        text.start()
        text.wait_until_tty_matches("1", "in 10 s; press Enter to cancel")
        text.wait_until_tty_matches("1", "target drives: /dev/vdb")
        text.fail("plymouth --ping")
        text.screenshot("text-progress")
        text.succeed("touch /run/losos-go")
        text.wait_until_tty_matches("1", "format\\+mount complete")
        text.wait_until_tty_matches("1", "This is a root shell")

    with subtest("in text, Enter cancels the countdown"):
        text.succeed("systemctl restart losos-installer.service")
        text.wait_until_tty_matches("1", "in 10 s; press Enter to cancel")
        text.send_key("ret")
        text.wait_until_tty_matches("1", "cancelled; nothing was erased")
        text.wait_until_tty_matches("1", "This is a root shell")

    with subtest("tty2 is the live log and tty3 remains a root shell"):
        text.succeed("chvt 2")
        text.wait_until_tty_matches("2", "losos-install")
        text.succeed("chvt 3")
        text.wait_until_tty_matches("3", "root@")

    with subtest("with a chip, nobody is asked how the disk opens"):
        text.shutdown()
        chip.start()
        chip.wait_until_tty_matches("2", "disk unlock: TPM2 where a chip is visible")
        chip.wait_for_text("Erasing and encrypting")
        chip.screenshot("chip-progress")
        chip.succeed("touch /run/losos-go")
        chip.wait_for_text("The disks are ready")
        chip.screenshot("chip-finished")
        dump = chip.succeed("${pkgs.cryptsetup}/bin/cryptsetup luksDump /dev/persist-vg/persist")
        assert "systemd-tpm2" in dump, dump
  '';
}
