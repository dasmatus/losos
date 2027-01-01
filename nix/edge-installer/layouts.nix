# The scripts that erase, format and mount the gateway's disks, one for each
# number of disks and kind of firmware: `uefi-1` to `bios-8`. They come from
# modules/disko.nix, as the installed system's mounts do, and are built here
# because the medium evaluates nothing.
{
  lib,
  pkgs,
  common,
  disko,
}:

let
  # As many as `Carried::most_disks` (backend/installer-core/src/carried.rs).
  most = 8;

  # Only the options the layout reads. Sixteen whole systems would take
  # gigabytes to evaluate.
  layout =
    bios: count:
    (lib.evalModules {
      modules = [
        "${common}/modules/disko/options.nix"
        "${common}/modules/disko/options-persist.nix"
        "${common}/modules/disko/layout.nix"
        ../../modules/disko.nix
        ./disks.nix
        {
          options = {
            assertions = lib.mkOption { type = lib.types.raw; };
            disko.devices = lib.mkOption { type = lib.types.raw; };
            losos = {
              bios = lib.mkOption { default = bios; };
              targetDrives = lib.mkOption { type = lib.types.listOf lib.types.str; };
              tpm.enable = lib.mkOption { default = true; };
              tpm.tang = lib.mkOption { default = [ ]; };
              storage.fillPercent = lib.mkOption { default = 90; };
            };
          };
          config.losos.targetDrives = lib.genList (n: "/dev/losos-install/drive${toString n}") count;
        }
      ];
    }).config.disko.devices;

  script =
    bios: count:
    (import disko { inherit lib; })._cliDestroyFormatMount { disko.devices = layout bios count; } pkgs;

  entry = bios: count: {
    name = "${if bios then "bios" else "uefi"}-${toString count}";
    # The answer to the question disko asks a person; the installer's
    # countdown has asked it by now.
    path = pkgs.writeShellScript "losos-edge-layout" ''
      exec ${script bios count}/bin/disko-destroy-format-mount --yes-wipe-all-disks
    '';
  };
in
pkgs.linkFarm "losos-edge-gateway-layouts" (
  lib.concatMap (bios: map (entry bios) (lib.range 1 most)) [
    false
    true
  ]
)
