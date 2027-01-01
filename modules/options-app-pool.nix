# Where the owner's apps keep their files (modules/apps/pool.nix).
# Imported by modules/options-split.nix.
{ lib, ... }:
{
  options.losos.apps.pool = lib.mkOption {
    type = lib.types.bool;
    default = true;
    description = ''
      Keep the files of the owner's apps and store services in the pool, in
      three copies on different boxes, while at least three boxes share their
      storage. This box encrypts them first. Off, or with fewer boxes, they
      stay on this box alone.
    '';
  };
}
