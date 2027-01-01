# Secure Boot for the installer medium, by losos-project/common's
# secure-boot module (losos.common.secureBoot), which says how it works: the
# medium's UEFI loader is one unified kernel image, whose signed command line
# carries the SHA-256 of the system image that stage 1 then checks.
#
# Imported by the `iso` system only. The installed system keeps its own
# loader (GRUB, modules/boot.nix); signing that means a key on the box for
# every nightly rebuild.
#
# `nix build` leaves the loader unsigned, because a build's outputs reach a
# public cache. `losos-sign-iso` (nix/packages.nix) signs the finished ISO in
# place: CI with the `SECURE_BOOT_DB_KEY` secret on main and on tags,
# nix/tests/secure-boot.nix with a throwaway key.
#
# The certificate (nix/keys/secure-boot-db.pem) goes on the ESP as
# `EFI/losos/losos-secure-boot.{cer,pem}` once the committed file carries
# one. An owner adds it to the firmware's `db` beside Microsoft's, not
# instead: Windows, other distributions and option ROMs need those.
{ config, ... }:

let
  cfg = config.losos.secureBoot;
in
{
  imports = [
    "${import ../nix/common.nix}/modules/secure-boot"
    ./ventoy.nix # Ventoy cannot patch the initrd in this loader
  ];

  losos.common.secureBoot = {
    inherit (cfg) enable;
    # As a string, so that the build depends on the file: common's module
    # puts it in a script with toString, which drops that from a path.
    certFile = "${cfg.certFile}";
  };
}
