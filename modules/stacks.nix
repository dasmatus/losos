# Swarm stacks: how an app or a store service runs on the box's rootless
# Docker (modules/docker.nix). Each account's daemon is the one manager of
# a one-box Swarm of its own, and every app or service is a stack in it:
# services with their health checks, secrets and configs, which Swarm keeps
# running, starts again after a reboot and rolls back when an update fails.
#
#   losos-stack up ACCOUNT NAME [PORT]   deploy, wait, keep or go back
#   losos-stack down ACCOUNT NAME        take it away
#   losos-stack halt ACCOUNT NAME        stop its containers for a while
#   losos-stack resume ACCOUNT NAME      start them again, and see it answers
#   losos-stack tidy                     finish what a closed account left
#
# Who writes a stack: losos-app-shape for the apps (modules/apps/), and
# losos-store-sync for the store's services (modules/quadlets.nix). Both put
# it in /var/lib/losos-stacks/held/NAME/next, which root alone opens:
#
#   stack.json     the stack file, Compose v3 as JSON
#   images.txt     the images it needs, `image platform pull` a line: `-` for
#                  any platform, `fresh` to fetch one the box has again
#   archives.txt   image archives in the Nix store to load first
#   asked          the hash the store compares a record's stack with
#   route, route-file  a store service's Traefik route, and where it goes
#                  once the stack works
#   secret-*, config-*  what its secrets and configs hold, until deployed
#
# Exit 3 says the stack itself does not work; 1, that it can be tried again.
#
# NAME is `app-<release>` or `store-<id>`. `up` moves NAME/next to NAME/work
# and deploys that. The stack that last worked is kept in NAME/current
# without what its secrets hold, which Swarm has.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.losos.docker;
  deploy = pkgs.writeShellApplication {
    name = "losos-stack";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.docker-client
      pkgs.gnugrep
      pkgs.gnused
      pkgs.jq
      pkgs.util-linux
      config.systemd.package
    ];
    text = lib.concatMapStringsSep "\n" builtins.readFile [
      ./stacks/docker.sh
      ./stacks/images.sh
      ./stacks/watch.sh
      ./stacks/keep.sh
      ./stacks/pause.sh
      ./stacks/deploy.sh
    ];
  };
in
{
  options.lososInternal.stacks.deploy = lib.mkOption {
    type = lib.types.package;
    internal = true;
    description = "losos-stack, which deploys a stack to an account's Docker or takes it away.";
  };

  config = lib.mkMerge [
    { lososInternal.stacks.deploy = deploy; }
    (lib.mkIf cfg.enable {
      systemd.tmpfiles.rules = [
        # Search only: a container's daemon goes through to the files its
        # app mounts, and lists nothing.
        "d /var/lib/losos-stacks 0711 root root -"
        "d /var/lib/losos-stacks/held 0700 root root -"
      ];
      # A stack removed while its account's side was closed comes back with
      # the daemon; this takes it away then.
      systemd.services.losos-stacks-tidy = {
        description = "Take away stacks removed while their account was closed";
        wantedBy = [ "multi-user.target" ];
        after = [
          "losos-docker-notshared.service"
          "losos-docker-shared.service"
          "losos-docker-kindashared.service"
        ];
        serviceConfig = {
          Type = "oneshot";
          ExecStart = "${lib.getExe deploy} tidy";
        };
      };
    })
  ];
}
