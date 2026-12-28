# The T3 Code machine of a box (losos.t3code): a virtual machine that runs
# the agents of the T3 Code on the box's edge (modules/edge-t3code.nix). It
# is the runner of modules/docker/machines.nix as a container `t3code` on
# the mesh daemon, not a Swarm service: a box is often a worker of its
# Swarm, and a worker cannot make a service.
#
# An ended container stays until the next start, so its log can say why it
# ended. The disk is the volume `t3code`, and nothing here deletes it. An
# agent may write to the guest's console, so what the container prints is
# only in Docker's log, never in the journal.
#
# The port is open on the box's loopback, where the tunnel client finds it,
# and shut to the LAN by the box's firewall, like a rented machine's. Below
# 32768 for pasta (edge/registrar/src/machines/place.rs).
{
  config,
  lib,
  pkgs,
  utils,
  ...
}:
let
  cfg = config.losos.t3code;
  gateway = config.losos.edgeGateway;
  inMesh =
    config.losos.docker.enable
    && config.losos.cluster.enable
    && config.lososInternal.machineImage != null;
  sharing = config.lososInternal.vmHost;

  daemon = "losos-docker-mesh.service";
  image = "losos-machine-image.service";
  docker = "${pkgs.docker-client}/bin/docker";
  port = 22350;
  # Gone with the daemon, and made again when the machine starts after it.
  userData = "/run/losos-docker/mesh/t3code-user-data";

  run = import ./t3code/run.nix {
    inherit config port userData;
    tools = import ./t3code/tools.nix {
      inherit pkgs;
      inherit (config.lososInternal.t3code) worker;
    };
  };
  secret = import ./t3code/secret.nix {
    inherit pkgs;
    registrar = gateway.registrar.package;
    inherit (gateway) tokenFile;
    document = import ./t3code/guest.nix { inherit pkgs; };
    file = userData;
  };
in
{
  config = lib.mkIf cfg.enable (
    lib.mkMerge [
      {
        # What the Machines page shows, also while nothing can run.
        systemd.services.lososd = lib.mkIf (config.losos.backend.package != null) {
          environment = {
            LOSOS_T3CODE = "1";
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
        lososInternal.tunnelServices.t3code = port;
        systemd.services.losos-t3code-machine = {
          description = "T3 Code machine";
          # By the image too: its first load can fail, which fails this
          # unit's start, and the load that works then starts it. By the
          # target because an Apply starts nothing that only a unit already
          # running wants.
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
            ExecStartPre = [
              "-${docker} rm --force t3code"
              secret
            ];
            ExecStart = "${docker} ${utils.escapeSystemdExecArgs run}";
            # The runner gives the guest 80 seconds to switch off.
            ExecStop = "-${docker} stop -t 95 t3code";
            TimeoutStopSec = 120;
            Restart = "always";
            RestartSec = 10;
            StandardOutput = "null";
            PrivateTmp = true;
            NoNewPrivileges = true;
          };
        };
      })
    ]
  );
}
