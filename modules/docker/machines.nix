# The image rented machines run in (nix/machine-image.nix), on a box that
# hosts them: losos.vms.host, sharing on, in the mesh. No registry holds it,
# so it is loaded from the store (load-image.nix). A machine that is running
# keeps the build it was started with.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  image = config.lososInternal.machineImage;
  inMesh = config.losos.cluster.enable && image != null;
  # New rentals ask for sharing. Turning it off ends none that is paid for.
  on = inMesh && config.lososInternal.vmHost;
in
{
  options.lososInternal.machineImage = lib.mkOption {
    type = lib.types.nullOr lib.types.package;
    default = null;
    internal = true;
    description = "The container image a rented virtual machine runs in.";
  };

  config = lib.mkMerge [
    # A box has sixteen places for machines, each a port and a service of its
    # tunnel (edge/registrar/src/machines/place.rs). All are offered from the
    # start; the edge takes the ones it has rented out. So they stay while the
    # box is in the mesh: with sharing off its rented machines run on, and
    # lososd turns it off by itself when no edge answers.
    (lib.mkIf inMesh {
      lososInternal.tunnelServices = lib.listToAttrs (
        map (slot: lib.nameValuePair "vm-${toString slot}" (22200 + slot)) (lib.range 0 15)
      );
    })
    (lib.mkIf on {
      # The processor's own; the wrong one of the two does not load.
      boot.kernelModules = [
        "kvm-intel"
        "kvm-amd"
      ];

      systemd.services.losos-machine-image = import ./load-image.nix { inherit pkgs image; } // {
        description = "Load the image rented virtual machines run in";
      };
    })
  ];
}
