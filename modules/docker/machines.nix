# The image rented machines run in (nix/machine-image.nix), on a box that
# hosts them: losos.vms.host, sharing on, in the mesh. No registry holds it,
# so it is loaded from the store into docker-mesh at each start, and an
# upgrade of the box brings the next one. A machine that is running keeps
# the build it was started with.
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
  daemon = "losos-docker-mesh.service";

  # A box has sixteen places for machines, each a port and a
  # service of its tunnel (edge/registrar/src/machines/place.rs). All are
  # offered from the start; the edge takes the ones it has rented out. So
  # they stay while the box is in the mesh: with sharing off its rented
  # machines run on, and lososd turns it off by itself when no edge answers.
  tunnel =
    slot:
    ", ${builtins.toJSON "${config.losos.edgeGateway.applianceId}:vm-${toString slot}"}: "
    + ''{ token: $token, local: "127.0.0.1:${toString (22200 + slot)}" }'';
in
{
  options.lososInternal.machineImage = lib.mkOption {
    type = lib.types.nullOr lib.types.package;
    default = null;
    internal = true;
    description = "The container image a rented virtual machine runs in.";
  };

  options.lososInternal.machineTunnels = lib.mkOption {
    type = lib.types.lines;
    default = lib.optionalString inMesh (lib.concatMapStringsSep "\n" tunnel (lib.range 0 15));
    internal = true;
    description = "The machines' entries in the tunnel's services (modules/proxy.nix), as jq.";
  };

  config = lib.mkIf on {
    # The processor's own; the wrong one of the two does not load.
    boot.kernelModules = [
      "kvm-intel"
      "kvm-amd"
    ];

    systemd.services.losos-machine-image = {
      description = "Load the image rented virtual machines run in";
      # With the daemon each time, also after a first start that failed: a
      # slow box's does, and the binding below then ends this unit too.
      wantedBy = [ daemon ];
      after = [ daemon ];
      bindsTo = [ daemon ];
      environment.DOCKER_HOST = "unix:///run/losos-docker/mesh/docker.sock";
      path = [
        pkgs.coreutils
        pkgs.docker-client
      ];
      # The daemon is started before it answers.
      script = ''
        for _ in $(seq 300); do
          docker version >/dev/null 2>&1 && break
          sleep 2
        done
        exec docker load --input ${image}
      '';
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        Restart = "on-failure";
        RestartSec = 30;
        TimeoutStartSec = "15min";
        PrivateTmp = true;
        NoNewPrivileges = true;
      };
    };
  };
}
