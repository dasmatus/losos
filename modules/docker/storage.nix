# Storage this box sold on the mesh: the server that runs beside each
# order's volume, and the places it is reached at.
#
# The edge makes one Swarm service per order on this box's docker-mesh
# (edge/registrar/src/storage/): restic's REST server, as nobody, on a
# volume of the `losos` driver as large as what was bought. No registry
# holds its image, so it is loaded from the store (load-image.nix).
#
# The buyer's box encrypts before it sends, so what is on this disk is
# ciphertext. An order that ran out has its server stopped and its volume
# kept, until the operator of the edge removes the service.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  image = config.lososInternal.storageImage;
  services = config.lososInternal.tunnelServices;
  service = name: builtins.toJSON "${config.losos.edgeGateway.applianceId}:${name}";
  entry = name: port: ''
    , ${service name}: { token: $token, local: "127.0.0.1:${toString port}" }
  '';
in
{
  options.lososInternal = {
    storageImage = lib.mkOption {
      type = lib.types.nullOr lib.types.package;
      default = null;
      internal = true;
      description = "The container image that serves a storage order's volume.";
    };

    storageHost = lib.mkOption {
      type = lib.types.bool;
      internal = true;
      readOnly = true;
      default = config.lososInternal.volumes && image != null && config.losos.sharingMyStorage;
      description = "Whether the edge may sell storage on this box: it can hold it and its owner shares.";
    };

    tunnelServices = lib.mkOption {
      type = lib.types.attrsOf lib.types.port;
      default = { };
      internal = true;
      description = ''
        What the mesh runs on this box and its edge reaches through the
        tunnel: the service's name after the box's, and its port on loopback.
      '';
    };

    tunnelEntries = lib.mkOption {
      type = lib.types.str;
      readOnly = true;
      internal = true;
      description = "The same services as the tunnel client's file lists them.";
    };
  };

  config = lib.mkMerge [
    { lososInternal.tunnelEntries = lib.concatStrings (lib.mapAttrsToList entry services); }
    (lib.mkIf (config.lososInternal.volumes && image != null) {
      # Sixteen places, one per order (edge/registrar/src/storage/berth.rs).
      # All are offered from the start; the edge takes the ones it has sold.
      # They stay with sharing off, so what was paid for runs its month out.
      lososInternal.tunnelServices = lib.listToAttrs (
        map (slot: lib.nameValuePair "store-${toString slot}" (22300 + slot)) (lib.range 0 15)
      );

      systemd.services.losos-storage-image = import ./load-image.nix { inherit pkgs image; } // {
        description = "Load the image that serves storage sold on the mesh";
      };
    })
  ];
}
