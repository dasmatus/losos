# The edge gateway on a PC of its own, and the stick that puts it there:
#
#   nix build .#losos-edge-iso             the installer medium
#   nixosConfigurations.edge-gateway-pc    what the installed disks boot
#   nixosConfigurations.iso-edge-gateway   the medium's own system
#
# The medium is the box's (`iso` in flake.nix) with one thing changed: it
# carries a finished system, and the installer copies that onto the disks in
# place of building a box (backend/src/installer/carried.rs). So it needs no
# network. The disks are laid out as a box's: one encrypted volume over all
# of them, opened by the TPM or by a key file (pc.nix).
#
# `iso-edge` in flake.nix is something else: it installs a box. The QCOW2
# (nix/edge-gateway-vm.nix) is this gateway for a hypervisor.
{ self, nixpkgs, system }:

let
  inherit (nixpkgs) lib;
  pkgs = nixpkgs.legacyPackages.${system};
  inherit (self.inputs) common disko;

  gateway = lib.nixosSystem {
    inherit system;
    modules = [
      self.nixosModules.edge
      common.nixosModules.disko
      common.nixosModules.branding
      ./pc.nix
    ];
  };

  # The four systems of losos-installer-core's `Carried`: the boot loader
  # and the way the volume opens are settled when a system is built, and
  # only the PC says which it needs.
  variant =
    { bios, tpm }:
    {
      name = "${if bios then "bios" else "uefi"}-${if tpm then "tpm" else "keyfile"}";
      path =
        (gateway.extendModules {
          modules = [
            {
              losos.bios = bios;
              losos.tpm.enable = tpm;
            }
          ];
        }).config.system.build.toplevel;
    };

  layouts = import ./layouts.nix { inherit lib pkgs common disko; };

  systems = pkgs.linkFarm "losos-edge-gateway-systems" (
    map variant (
      lib.cartesianProduct {
        bios = [
          false
          true
        ];
        tpm = [
          true
          false
        ];
      }
    )
    ++ [
      {
        name = "layouts";
        path = layouts;
      }
    ]
  );
in
{
  edge-gateway-pc = gateway;

  iso-edge-gateway = self.nixosConfigurations.iso.extendModules {
    modules = [
      ./medium.nix
      {
        losos.installer.carriedSystem = systems;
        _module.args.losos-ctl = self.packages.${system}.losos-ctl;
      }
    ];
  };
}
