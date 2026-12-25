# The program that copies a service's tables as the account that owns them
# (nix/copy-db.nix), for whatever starts as root: the backup and imports.
# modules/defaults.nix sets it; a system without those defaults builds it.
{ lib, pkgs, ... }:

{
  options.lososInternal.copyDb = lib.mkOption {
    type = lib.types.package;
    internal = true;
    default = (import ../nix/packages.nix { inherit pkgs; }).losos-copy-db;
    defaultText = lib.literalMD "nix/copy-db.nix";
    description = "The package with losos-copy-db.";
  };
}
