# The startup sound: the box plays the last seven seconds of the launch
# film's score once it is up, as the splash opens its status panel, by
# losos-project/common's startup-sound module (losos.common.startupSound).
#
# The sound is code, not a recording: common synthesises it at build time
# (losos.common.branding.sound). It plays on every playback device ALSA
# finds, and a box without a sound card plays nothing.
#
# The box reboots itself every night at 00:07, and after an upgrade that
# changed the kernel. Those reboots stay quiet: a shutdown for a reboot
# leaves a marker that the next start removes instead of playing.
{ config, ... }:

{
  imports = [ "${import ../nix/common.nix}/modules/startup-sound" ];

  losos.common.startupSound = {
    inherit (config.losos.startupSound) enable;
    # With the console up, the splash has its panel, so the sound and the
    # panel arrive together.
    after = [
      "sound.target"
      "losos-console.service"
    ];
  };
}
