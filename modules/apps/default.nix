# Apps on this box: the ones the owner installs (an app in the LosOS app
# format, a Compose file) and the box's own (losos.apps.builtin). Every
# one runs as Podman quadlets, rootless, as the account in its record:
# `notshared` for the owner's, `shared` or `kindashared` for what the
# store installs on the side of the box a mesh or the local gateways
# touch. Nothing runs in a cluster and nothing is a Helm chart.
#
# lososd decides (backend/src/apps.rs); these files provide what it starts:
#
#   job.nix            losos-apps, the transient job that shapes and starts
#                      an app or takes it away.
#   job-repo.nix       its helpers for the owner's apps repository.
#   quadlet-text.nix   one Compose service as a .container file, shared
#                      with the store (modules/quadlets.nix).
#   quadlet-units.nix  the start and stop of one app's units.
#   podman.nix         the accounts' Podman, losos-podman-app@<name> and
#                      the start of every app at boot.
#   traefik.nix        the LAN ports of the apps.
#   builtin.nix        the box's own apps.
#
# WHY THE SHAPING. backend/src/compose.rs puts every service on the host
# network under the account's own uid, with no capabilities and its
# volumes as folders in that account's data domain, and refuses an app
# that needs more. The non-root uid keeps an app on the host network out
# of lososd's API (the OUTPUT rule in modules/daemon.nix).
#
# THE APPS REPO. A Git repository owned by `notshared`, apart from the
# box's configuration in /etc/nixos: one folder per installed app of the
# owner's with its Compose file and files, one commit per change.
{
  pkgs,
  lib,
  config,
  ...
}:

let
  common = import ./common.nix { inherit pkgs lib config; };
  inherit (common)
    builtinNames
    cfg
    enabled
    stateDir
    traefikDir
    ;
  appsJob = import ./job.nix {
    inherit
      pkgs
      lib
      config
      common
      ;
  };
in
{
  imports = [
    ./podman.nix
    ./traefik.nix
    ./builtin.nix
  ];

  config = lib.mkMerge [
    # The seam the store reads (modules/quadlets.nix): defined even on a
    # box with no backend package, so there is only ever one
    # compose-to-quadlet translation in this tree.
    {
      lososInternal.apps = {
        quadletGenerator = import ./quadlet-text.nix { inherit pkgs; };
        quadletService = common.quadletService "notshared";
        quadletServices = lib.genAttrs common.appUsers common.quadletService;
        inherit traefikDir;
      };
    }

    (lib.mkIf enabled {
      systemd.services.lososd.environment = {
        LOSOS_APPS_JOB = lib.getExe appsJob;
        LOSOS_APPS_DIR = stateDir;
        LOSOS_APPS_PORTS = "${toString cfg.ports.from}-${toString cfg.ports.to}";
        LOSOS_APPS_BUILTIN = lib.concatStringsSep "," builtinNames;
      };

      assertions = [
        {
          assertion = cfg.ports.from <= cfg.ports.to && cfg.ports.from >= 1024;
          message = "losos.apps.ports must be a range from 1024 up, with `from` at most `to`.";
        }
      ];
    })
  ];
}
