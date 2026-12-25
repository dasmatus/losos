# Rented jobs on the edge (losos.edgeGateway.jobs): which images a job may
# run and how much memory a vCPU brings. The registrar
# (edge/registrar/src/server/jobs.rs) starts each job as a run-once service
# on the mesh's Docker Swarm, through docker-mesh's socket. Imported by
# modules/edge.nix, which hands `lososInternal.registrarArgs` to `serve`.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.edgeGateway;
  rules = pkgs.writeText "losos-jobs.json" (
    builtins.toJSON {
      inherit (cfg.jobs) images;
      memoryMibPerVcpu = cfg.jobs.memoryPerVcpu;
    }
  );
in
{
  options.lososInternal.registrarArgs = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    internal = true;
    default = [ ];
    description = "What `losos-registrar serve` is told by the modules beside modules/edge.nix.";
  };

  options.losos.edgeGateway.jobs = {
    enable = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Run rented jobs: a buyer's container that starts once on the box
        whose compute hours they bought, inside that box's compute window,
        and is billed by the vCPU-hour. Needs the market and the mesh.
      '';
    };
    images = lib.mkOption {
      type = lib.types.listOf (lib.types.strMatching "[^@[:space:]]+@sha256:[0-9a-f]{64}");
      default = [ ];
      example = [
        "docker.io/library/python@sha256:0000000000000000000000000000000000000000000000000000000000000000"
      ];
      description = ''
        The images a rented job may run, each pinned by its digest, so a box
        never runs a tag that changed after the operator looked at it.
      '';
    };
    memoryPerVcpu = lib.mkOption {
      type = lib.types.ints.between 128 65536;
      default = 2048;
      description = ''
        The most memory, in MiB, a job may ask for per vCPU. Buyers pay for
        vCPU-hours only, so this is what one of them brings with it.
      '';
    };
  };

  config = lib.mkIf (cfg.enable && cfg.jobs.enable) {
    assertions = [
      {
        assertion = cfg.market.enable && cfg.cluster.enable;
        message = "losos.edgeGateway.jobs needs losos.edgeGateway.market.enable and losos.edgeGateway.cluster.enable: jobs are paid through the market and run on the mesh.";
      }
      {
        assertion = cfg.jobs.images != [ ];
        message = "losos.edgeGateway.jobs.enable needs at least one image in losos.edgeGateway.jobs.images.";
      }
    ];
    lososInternal.registrarArgs = [
      "--engine-socket"
      "/run/losos-docker/mesh/docker.sock"
      "--jobs-file"
      "${rules}"
    ];
  };
}
