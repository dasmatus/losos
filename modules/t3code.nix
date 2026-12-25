# T3 Code on virtual machines of the owner's own (losos.t3code): the runner
# of modules/docker/machines.nix, one unit `losos-t3code-<n>` per machine on
# the mesh daemon. Containers, not Swarm services: a box is often a worker
# of its Swarm, and a worker cannot make a service.
#
# An ended container stays until the next start, so its log can say why it
# ended. The disk is the volume `t3code-<n>`. A lower `machines` stops the
# units above it, and nothing here deletes their disks. The guest's console
# shows the sign-in code, so what the container prints is only in Docker's
# log, never in the journal.
{
  config,
  lib,
  pkgs,
  utils,
  ...
}:
let
  cfg = config.losos.t3code;
  inMesh =
    config.losos.docker.enable
    && config.losos.cluster.enable
    && config.lososInternal.machineImage != null;
  sharing = config.lososInternal.vmHost;

  daemon = "losos-docker-mesh.service";
  image = "losos-machine-image.service";
  docker = "${pkgs.docker-client}/bin/docker";
  run = import ./t3code/run.nix {
    inherit config;
    userData = import ./t3code/guest.nix { inherit pkgs; };
    tools = import ./t3code/tools.nix { inherit pkgs; };
  };

  unit =
    number:
    let
      name = "t3code-${toString number}";
    in
    lib.nameValuePair "losos-${name}" {
      description = "T3 Code machine ${toString number}";
      # By the image too: its first load can fail, which fails this unit's
      # start, and the load that works then starts it. By the target because
      # an Apply starts nothing that only a unit already running wants.
      wantedBy = [
        "multi-user.target"
        daemon
        image
      ];
      after = [
        daemon
        image
      ];
      bindsTo = [
        daemon
        image
      ];
      startLimitIntervalSec = 0;
      environment.DOCKER_HOST = "unix:///run/losos-docker/mesh/docker.sock";
      serviceConfig = {
        ExecStartPre = "-${docker} rm --force ${name}";
        ExecStart = "${docker} ${utils.escapeSystemdExecArgs (run { inherit name number; })}";
        # The runner gives the guest 80 seconds to switch off.
        ExecStop = "-${docker} stop -t 95 ${name}";
        TimeoutStopSec = 120;
        Restart = "always";
        RestartSec = 10;
        StandardOutput = "null";
        PrivateTmp = true;
        NoNewPrivileges = true;
      };
    };
in
{
  config = lib.mkIf cfg.enable (
    lib.mkMerge [
      {
        # What the Machines page shows, also while nothing can run.
        systemd.services.lososd = lib.mkIf (config.losos.backend.package != null) {
          environment = {
            LOSOS_T3CODE_MACHINES = toString cfg.machines;
            LOSOS_T3CODE_BLOCKED =
              if !sharing then
                "sharing"
              else if !inMesh then
                "mesh"
              else
                "";
          };
        };
      }
      (lib.mkIf (sharing && inMesh) {
        systemd.services = lib.listToAttrs (map unit (lib.range 1 cfg.machines));
      })
    ]
  );
}
