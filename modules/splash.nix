# The boot screen, and the status box on it: Plymouth with a LosOS theme
# (modules/splash/losos.script) that opens with the logo's animation (the
# salmon swims in and turns up beside the name, over a hatched rule that
# fills as the box boots) on the dark palette and, under it, a panel. While the box boots the panel says it is starting; once
# it is up, modules/console.nix sends it the rows it would otherwise print on
# tty1 (the address to open, and the warning a box without a TPM chip
# carries), and the splash stays on screen as the box's face.
#
# Plymouth normally quits when the boot finishes. Here nothing asks it to:
# plymouth-quit and plymouth-quit-wait are taken out of multi-user.target,
# and there is no display manager to quit it either. tty1 then keeps the
# picture, and kernel messages no longer land on top of the status the way
# they do on the text banner. Esc shows the boot log and Esc again hides it.
# The other consoles keep their login prompts behind Alt+F2 to Alt+F6.
#
# Plymouth draws on the display it finds in its first seconds, which on a
# UEFI machine is the firmware's framebuffer. A BIOS machine hands GRUB's
# graphics mode on to the kernel for the same reason. Where there is still
# none (a machine whose graphics driver loads late, no screen at all)
# Plymouth runs in text mode, and tty1 shows the text banner. With
# losos.splash.enable = false the box boots in text and tty1 shows the text
# banner too.
#
# The installer medium boots under the same screen. There the panel is the
# installer's (modules/installer.nix, backend/installer-core/src/screen.rs): the
# firmware menu answered with a key press, the steps as they run, and how
# the install ended. Without a display it runs in text on tty1 as before.
{
  config,
  lib,
  pkgs,
  ...
}:

let
  enable = config.losos.splash.enable;
  plymouth = config.boot.plymouth.package;
  inherit (config.losos.common.branding) art palette;

  # The caption: "LosOS <tag> is starting", or on the installer medium
  # "LosOS <tag> installer is starting".
  name = lib.concatStringsSep " " (
    [ "LosOS" ]
    ++ lib.optional (config.system.image.version != null) config.system.image.version
    ++ lib.optional config.losos.installer.autorun "installer"
  );
in
lib.mkIf enable {
  # Plymouth, the theme's fonts and a quiet console come with
  # losos-project/common's boot screen; the drawing code is LosOS's own.
  losos.common.branding.splash = {
    enable = true;
    script = builtins.toFile "losos.script" (
      builtins.readFile ./splash/panel.script + builtins.readFile ./splash/losos.script
    );
    description = "The LosOS logo and the box's status";
    # The palette, plus the warning yellow from modules/branding.nix's
    # console palette.
    colours = {
      inherit (palette)
        ground
        ink
        muted
        accent
        ;
      warn = "#dbb35e";
    };
    variables = { inherit name; };
    images = {
      "fish.png" = "${art.fish}/fish.png";
      "fish-square.png" = "${art.fish}/fish-square.png";
      "hatch.png" = art.hatch;
    };
    # The panel is the blue that palette puts behind the tty1 banner.
    swatches = {
      panel = "#0d2a2f";
      inherit (palette)
        accent
        muted
        sunk
        line
        ;
    };
  };

  # GRUB already draws in this mode (modules/branding.nix); "keep" leaves it
  # to the kernel as a framebuffer Plymouth can draw on from stage 1.
  boot.loader.grub.gfxpayloadBios = "keep";

  # The firmware's framebuffer shows the kernel's messages until Plymouth
  # takes the screen in stage 1. Errors still print, and every message is in
  # the journal and behind Esc.
  boot.kernelParams = [ "quiet" ];

  # Nothing quits the splash at the end of the boot.
  systemd.services.plymouth-quit.wantedBy = lib.mkForce [ ];
  systemd.services.plymouth-quit-wait.wantedBy = lib.mkForce [ ];

  # At shutdown the running splash says the box is restarting or shutting
  # down. Plymouth's own reboot and poweroff units start a second plymouthd,
  # which finds this one running and leaves it be, so the mode comes from
  # here. Ordered before losos-console, so it is stopped after it and no
  # status row lands on top. Never restarted by a switch: a nightly
  # upgrade must not read as a shutdown.
  systemd.services.losos-splash-mode = {
    description = "Tell the boot screen when the box shuts down";
    wantedBy = [ "multi-user.target" ];
    after = [ "plymouth-start.service" ];
    before = [ "losos-console.service" ];
    restartIfChanged = false;
    path = [
      plymouth
      config.systemd.package
      pkgs.gnugrep
    ];
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
      ExecStart = "${pkgs.coreutils}/bin/true";
    };
    preStop = ''
      if systemctl list-jobs --no-legend | grep -Eq '(reboot|kexec|soft-reboot)\.target'; then
        plymouth update --status=losos-mode:reboot || true
      else
        plymouth update --status=losos-mode:shutdown || true
      fi
    '';
  };
}
