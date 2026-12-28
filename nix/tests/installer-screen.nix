# nixos-test-vms config for the installer on the medium's boot screen
# (modules/installer.nix, modules/splash.nix, backend/installer-core/src/screen).
#
# Booting the stick runs the installer on tty1. Where the boot screen draws,
# the installer runs under it and its panel is the installer's screen: the
# firmware menu answered with a key, the unlock menu on a machine with a TPM2
# chip, the steps, and how it ended. Where it
# does not, tty1 shows the same in text. Both are wiring facts (who owns
# tty1, who reads the keyboard, what is left on the screen afterwards) that
# only a booted machine shows.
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

  # A TPM2 chip in the machine: the unlock menu follows the firmware menu.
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
    def listening(machine):
        return machine.execute("pgrep -f '[w]atch-keystroke'")[0] == 0

    def menu_shown(machine, times):
        # The installer notes the menu in tty1's text, under the picture.
        # Answering inside its 30 s matters more than reading it first:
        # OCR under emulation is slower than that.
        def shown(_):
            lines = machine.get_tty_text("1").count("firmware menu on the boot screen")
            return lines >= times and listening(machine)
        retry(shown)

    def press(machine, key, taken):
        # Plymouth drops a key that comes just before a menu listens, so press
        # again until it is taken. A menu that never takes it fails in a minute.
        def pressed(_):
            machine.send_key(key)
            machine.sleep(6)
            return taken()
        retry(pressed, timeout_seconds=60)

    splash.start()

    with subtest("the installer owns tty1, under the splash"):
        splash.wait_for_console_text("Started The LosOS installer on tty1")
        splash.wait_for_unit("losos-installer.service")
        splash.fail("systemctl is-active getty@tty1.service")
        splash.succeed("plymouth --ping")
        splash.succeed("${mode} | grep -qx graphics")

    with subtest("the firmware menu is on the panel and takes a key"):
        menu_shown(splash, 1)
        # The panel's opening, slow under emulation, well inside the 30 s.
        splash.sleep(8)
        splash.screenshot("menu")
        press(splash, "1", lambda: "firmware mode: BIOS" in splash.get_tty_text("1"))

    with subtest("the steps, with the running one marked"):
        splash.wait_for_text("Erasing and encrypting")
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
        # UEFI, on a machine that booted the stick in BIOS mode.
        splash.succeed("systemctl restart plymouth-start.service")
        splash.succeed("systemctl restart losos-installer.service")
        menu_shown(splash, 2)
        press(splash, "2", lambda: "cannot install for UEFI" in splash.get_tty_text("2"))
        splash.wait_for_text("The install failed")
        splash.wait_for_text("UEFI")
        splash.screenshot("failed")
        splash.send_key("ret")
        splash.wait_until_fails("plymouth --ping")

    with subtest("without the splash, the same on tty1 in text"):
        text.start()
        text.wait_until_tty_matches("1", "Choose the firmware mode")
        text.fail("plymouth --ping")
        text.screenshot("text-menu")
        text.send_chars("1\n")
        text.wait_until_tty_matches("1", "target drives: /dev/vdb")
        text.succeed("touch /run/losos-go")
        text.wait_until_tty_matches("1", "format\\+mount complete")
        text.wait_until_tty_matches("1", "This is a root shell")

    with subtest("tty2 is the live log and tty3 remains a root shell"):
        text.succeed("chvt 2")
        text.wait_until_tty_matches("2", "losos-install")
        text.succeed("chvt 3")
        text.wait_until_tty_matches("3", "root@")

    with subtest("with a chip, the unlock menu, and back from the Tang question"):
        text.shutdown()
        chip.start()
        menu_shown(chip, 1)
        press(chip, "1", lambda: "firmware mode: BIOS" in chip.get_tty_text("1"))
        chip.wait_until_tty_matches("1", "unlock menu on the boot screen")
        chip.sleep(8)
        chip.screenshot("unlock-menu")
        # 3 is the Tang server; an empty answer goes back to the menu.
        chip.send_key("3")
        chip.wait_until_tty_matches("1", "unlock: The TPM chip and a Tang server")
        chip.sleep(8)
        chip.screenshot("unlock-tang")
        press(chip, "ret", lambda: listening(chip))
        press(chip, "4", lambda: "unlock: A key on" in chip.get_tty_text("1"))
        chip.wait_for_text("Erasing and encrypting")
        chip.succeed("touch /run/losos-go")
        chip.wait_for_text("The disks are ready")
        chip.wait_for_text("TPM chip holds")
  '';
}
