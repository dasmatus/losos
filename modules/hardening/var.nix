# noexec on /var. Every service keeps its state there, so whoever gets one
# to write a file for them could otherwise run it. The box's own programs
# are all in the Nix store, and /tmp stays executable for Nix's builds.
#
# Containers are not touched: their files are an overlay mount of their
# own, and an app's data folder is in its account's home.
{
  lib,
  config,
  options,
  pkgs,
  ...
}:

let
  # /var is a mount only where impermanence makes it one: not in a test VM
  # that leaves it out, nor in the disk images, which persist nothing.
  persisted = options.environment ? persistence && config.environment.persistence ? "/persist";
  ci = config.lososInternal.ci.live;
  jobs = "/var/lib/losos-ci-runner/jobs";
in
{
  config = lib.mkIf config.losos.hardening.enable {
    # impermanence binds /var in the initrd and takes no options for it, so
    # the bind mount is tightened here, before any service starts, and on a
    # running box by the update that brings this unit.
    systemd.services.losos-var-noexec = lib.mkIf persisted {
      description = "Refuse to run programs from /var";
      wantedBy = [ "local-fs.target" ];
      before = [ "local-fs.target" ];
      unitConfig = {
        DefaultDependencies = false;
        RequiresMountsFor = "/var /persist";
      };
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        # All three options: the remount drops whatever it does not name.
        # The same files are at /persist/var too, which has to stay
        # executable for the store beside it, so only root may go in there.
        ExecStart = [
          "${lib.getExe' pkgs.util-linux "mount"} -o remount,bind,nosuid,nodev,noexec /var"
          "${lib.getExe' pkgs.coreutils "chmod"} 0700 /persist"
        ];
      };
    };

    # A Mesh CI job builds programs in its checkout and runs them, in a
    # container that has the checkout mounted. The account's user manager
    # starts those, so the exception is a mount of the box's and not of the
    # runner's unit. tmpfiles gives the folder its owner afterwards.
    systemd.mounts = lib.mkIf ci [
      {
        description = "Mesh CI's job folder, where a build runs what it made";
        what = jobs;
        where = jobs;
        type = "none";
        options = "bind,nosuid,nodev,exec";
        wantedBy = [ "local-fs.target" ];
        requiredBy = [ "losos-ci-runner.service" ];
        before = [ "losos-ci-runner.service" ];
      }
    ];
  };
}
