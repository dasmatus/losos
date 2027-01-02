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

  # cryptsetup sizes a key's cost by the memory of the PC it formats on, up
  # to 1 GB, and a gateway moved to less could not open its disk. The key
  # file is 2048 random bytes, which a cost does nothing for, so it gets the
  # cheapest kind, as systemd-cryptenroll gives the TPM's.
  cheapKey.lvm_vg.persist-vg.lvs.persist.content.extraFormatArgs = [
    "--pbkdf=pbkdf2"
    "--pbkdf-force-iterations=1000"
  ];

  script =
    bios: count:
    (import disko { inherit lib; })._cliDestroyFormatMount {
      disko.devices = lib.recursiveUpdate (layout bios count) cheapKey;
    } pkgs;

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
