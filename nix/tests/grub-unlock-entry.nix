# For the Tang tests (network-unlock.nix, edge-unlock.nix): a box whose
# unlock entry the test picks by GRUB's saved_entry, and whose image can be
# built before there is a JWE.
#
# modules/network-unlock.nix puts /etc/keys/persist.jwe in the initrd as a
# secret, and GRUB's installer refuses a current generation whose secret is
# missing. A real box has the file before its first bootloader install; the
# test's image build does not (the test makes the JWE later and installs
# the bootloader again). The image build activates the system under
# nixos-enter (IN_NIXOS_ENTER), before its bootloader install: only there
# an empty stand-in is put down, and the install takes it away again.
{ lib, ... }:
{
  # The installed box boots GRUB on UEFI too (modules/boot.nix), and OVMF
  # starts its removable copy without EFI variables.
  boot.loader.grub.default = "saved";
  system.activationScripts.losos-jwe-stand-in = ''
    if [ -n "''${IN_NIXOS_ENTER:-}" ] && [ ! -e /etc/keys/persist.jwe ]; then
      mkdir -p /etc/keys
      : > /etc/keys/persist.jwe
      : > /etc/keys/.persist.jwe-stand-in
    fi
  '';
  boot.loader.grub.extraInstallCommands = lib.mkAfter ''
    if [ -e /etc/keys/.persist.jwe-stand-in ]; then
      rm -f /etc/keys/persist.jwe /etc/keys/.persist.jwe-stand-in
    fi
  '';
}
