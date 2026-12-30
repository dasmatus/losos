# What the installer medium calls itself: LosOS, by losos-project/common's
# live-branding module (losos.common.liveBranding).
#
# Imported by the `iso` system only. The stock installer profile names
# everything after NixOS: the boot menu and its background, the volume label,
# the file name, the console banner, the host name, os-release and the
# "Welcome to" line systemd prints at boot. The module renames each of them
# and leaves the names tools read: the `nixos` user, /etc/nixos,
# `nixos-install`. The installed box keeps ID=nixos (modules/branding.nix).
#
# The shared half, the name and the release tag, is in modules/branding.nix.
{
  imports = [ "${import ../nix/common.nix}/modules/live-branding" ];

  losos.common.liveBranding = {
    enable = true;
    # The label stage 1 finds the medium by (`root=LABEL=`), and the one a
    # desktop shows for the stick. nix/disk-images.nix forces its own for
    # the closure-carrying medium.
    volumeId = "LOSOS_INSTALLER";
  };
}
