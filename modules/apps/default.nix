# Apps on this box: the ones the owner installs (an app in the LosOS app
# format, a Compose file) and the box's own (losos.apps.builtin). Every one
# is a Swarm stack (modules/stacks.nix) on the rootless Docker of the
# account in its record: `notshared` for the owner's, `shared` or
# `kindashared` for the side of the box a mesh or the local gateways touch.
#
# lososd decides (backend/src/apps.rs); these files provide what it starts:
#
#   job.nix          losos-apps, the transient job that shapes and deploys
#                    an app or takes it away.
#   job-repo.nix     the job's half that writes the apps repo.
#   from-podman.nix  apps from before they ran on Docker, moved at boot.
#   traefik.nix      the LAN ports of the apps.
#   builtin.nix      the box's own apps.
#   pool.nix         their files in the pool, when paired boxes make one up.
#
# WHY THE SHAPING. backend/apps-core puts every service on the host
# network of the account's Docker, under a uid of the container's own, with
# no capabilities and its volumes as folders in the account's data domain,
# and refuses an app that needs more. The non-root uid keeps an app out of
# lososd's API (the OUTPUT rule in modules/daemon.nix).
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
    appUsers
    appsOn
    builtinNames
    builtinTaken
    cfg
    enabled
    repoHome
    reservedArg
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
    ../stacks.nix
    ./from-podman.nix
    ./traefik.nix
    ./builtin.nix
    ./builtin-gone.nix
    ./pool.nix
  ];

  config = lib.mkMerge [
    # The store writes its services' routes beside the apps'
    # (modules/quadlets.nix).
    { lososInternal.apps = { inherit traefikDir; }; }

    (lib.mkIf appsOn {
      losos.docker.enable = lib.mkDefault true;
      # modules/configuration.nix defines these accounts on a real box; the
      # low priority still makes a valid user in a test VM that declares none.
      users.users = lib.genAttrs appUsers (u: {
        isNormalUser = lib.mkOverride 500 true;
        group = lib.mkOverride 500 u;
      });
      users.groups = lib.genAttrs appUsers (_: { });
      systemd.tmpfiles.rules = [
        "d /var/lib/losos-podman 0755 root root -"
        "d ${repoHome} 0700 notshared notshared -"
      ];
    })

    (lib.mkIf enabled {
      systemd.services.lososd.environment = {
        LOSOS_APPS_JOB = lib.getExe appsJob;
        LOSOS_APPS_DIR = stateDir;
        LOSOS_APPS_PORTS = "${toString cfg.ports.from}-${toString cfg.ports.to}";
        LOSOS_APPS_BUILTIN = lib.concatStringsSep "," builtinNames;
        # lososd checks an app's ports before it saves it, as the job does.
        LOSOS_APPS_RESERVED_PORTS = reservedArg;
        LOSOS_APPS_TAKEN_PORTS = lib.concatStringsSep "," builtinTaken;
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
