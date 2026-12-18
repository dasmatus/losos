# Boot assessment, from losos-project/common (`common.nixosModules.boot-assessment`).
#
# The box upgrades itself at night with no one at a console, so a
# generation that cannot boot must not stay the default. GRUB counts a new
# generation's starts in its environment block on the ESP; a start that
# panics, hangs in the initrd or fails the health gate below reboots and
# spends one, and after three GRUB starts the last generation that passed
# the gate instead. A generation that ran out of starts is never tried
# again, so the nightly rebuild of the same tree cannot loop.
#
# The ESP of a box installed when LosOS still booted UEFI machines with
# systemd-boot holds systemd-boot's copies of five kernels and initrds.
# GRUB copies its own, and both do not fit in 500 MiB, so the switch that
# installs GRUB first removes systemd-boot's entries and files for every
# generation but the running one. That one stays bootable from systemd-boot
# until GRUB has started the box, and then goes too.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  esp = config.boot.loader.efi.efiSysMountPoint;
  leaveSystemdBoot = pkgs.writeShellApplication {
    name = "losos-leave-systemd-boot";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.gnugrep
      pkgs.findutils
    ];
    text = builtins.readFile ./boot-assessment/leave-systemd-boot.sh;
  };
in
{
  # `install` only (flake.nix): the live medium has no generations.
  imports = [ "${import ../nix/common.nix}/modules/boot-assessment" ];

  losos.common.bootAssessment = {
    enable = true;
    tries = 3;
    healthGate = {
      # The two the owner reaches the box through: the web pages and the
      # admin API behind them.
      units = [ "nginx.service" ] ++ lib.optional (config.losos.backend.package != null) "lososd.service";
      # A slow mini-PC's first start after an upgrade rebuilds caches.
      timeout = 900;
    };
  };

  # Before the bootloader install of a switch or boot: systemd-boot's
  # entries and files, except the running generation's.
  system.preSwitchChecks.losos-leave-systemd-boot = lib.mkIf (!config.losos.bios) ''
    case "''${2:-}" in
      switch | boot) ESP=${esp} ${lib.getExe leaveSystemdBoot} --keep-running ;;
    esac
  '';

  # Once GRUB has started the box (it puts BOOT_IMAGE= on the kernel's
  # command line, systemd-boot does not), the rest.
  systemd.services.losos-leave-systemd-boot = lib.mkIf (!config.losos.bios) {
    description = "Remove what systemd-boot left on the ESP";
    wantedBy = [ "multi-user.target" ];
    after = [ "local-fs.target" ];
    unitConfig.ConditionPathExists = "${esp}/loader";
    environment.ESP = esp;
    serviceConfig = {
      Type = "oneshot";
      ExecStart = "${lib.getExe leaveSystemdBoot} --if-grub";
    };
  };
}
