# Docker volumes with copies on several paired boxes (backend/volumes,
# handbook in-depth/docker): the volume driver `losos` of every account's
# Docker, while the box is in the mesh.
#
# Two services share the work:
#   losos-hivemind  holds this box's copies in its own state directory and
#                   carries requests between boxes on its sealed links. Its
#                   socket for them is as closed as its control socket.
#   losos-volumes   root. Answers Docker's plugin calls on one socket per
#                   account, and turns a volume into a folder: a disk served
#                   to the kernel over NBD on a Unix socket, with ext4 on it.
#
# losos-volumes mounts for the containers, so it has the host's own mount
# namespace: any setting that gives it another (ProtectSystem, PrivateTmp,
# ProtectKernelModules and their like) would hide every volume from Docker.
# It opens no port and speaks Unix sockets and netlink only.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  losos = config.losos;
  package = losos.docker.volumes.package;
  side = config.lososInternal.swarmSide;
  live = side.live && losos.docker.enable && side.hivemind && package != null;

  # The daemon users of modules/docker.nix, by account.
  daemons = lib.mapAttrs' (user: made: {
    name = lib.removePrefix "docker-" user;
    value = made;
  }) (lib.filterAttrs (user: _: lib.hasPrefix "docker-" user) config.users.users);

  firstSubId = user: toString (lib.head user.subUidRanges).startUid;

  # Rootless Docker looks for plugins in its home directory. A start step of
  # its unit would keep the unit's clean-up from running after a hard stop,
  # so the file is there before the unit.
  plugin =
    account:
    let
      home = "/var/lib/losos-docker/${account}";
      folder.d = {
        user = "docker-${account}";
        group = "docker-${account}";
        mode = "0700";
      };
    in
    {
      ${home} = folder;
      "${home}/.local" = folder;
      "${home}/.local/lib" = folder;
      "${home}/.local/lib/docker" = folder;
      "${home}/.local/lib/docker/plugins" = folder;
      "${home}/.local/lib/docker/plugins/losos.spec"."L+".argument = toString (
        pkgs.writeText "losos.spec" "unix:///run/losos-volumes/${account}.sock"
      );
    };

  introduce = account: {
    name = "losos-docker-${account}";
    value = {
      # Down before the volumes it uses, up after them.
      after = [ "losos-volumes.service" ];
      wants = [ "losos-volumes.service" ];
      # A volume's mount dies with losos-volumes; restarting Docker with it
      # gives every container a fresh one.
      partOf = [ "losos-volumes.service" ];
    };
  };
in
{
  options.lososInternal.volumes = lib.mkOption {
    type = lib.types.bool;
    internal = true;
    readOnly = true;
    default = live;
    description = "Whether this box's Docker has the volume driver.";
  };

  config = lib.mkIf live {
    boot.kernelModules = [
      "nbd"
      "dm_crypt"
    ];
    # Read again while losos-volumes runs, which a rebuild does not restart:
    # an account that gets a Docker later gets its socket within seconds.
    environment.etc."losos/volume-accounts".text = lib.concatLines (
      lib.mapAttrsToList (account: user: "${account}:${firstSubId user}") daemons
    );
    systemd.tmpfiles.settings.losos-volumes = lib.mkMerge (map plugin (lib.attrNames daemons));
    # A disk per mounted volume.
    boot.extraModprobeConfig = "options nbd nbds_max=64 max_part=0";

    systemd.services = {
      # The hive plugin runs `losos-volumes survey` for the combined storage
      # in Settings › Mesh.
      lososd.path = [ package ];

      losos-hivemind.environment.LOSOS_HIVEMIND_VOLUMES = "/run/losos-hivemind/volumes.sock";

      losos-volumes = {
        description = "Docker volumes with copies on paired boxes";
        wantedBy = [ "multi-user.target" ];
        after = [
          "losos-hivemind.service"
          "systemd-modules-load.service"
        ];
        wants = [ "losos-hivemind.service" ];
        # A restart takes every mounted volume from its containers. The new
        # version starts with the nightly reboot.
        restartIfChanged = false;
        path = [
          pkgs.cryptsetup
          pkgs.nbd
          pkgs.e2fsprogs
          pkgs.util-linux
        ];
        environment = {
          LOSOS_HIVEMIND_VOLUMES = "/run/losos-hivemind/volumes.sock";
          LOSOS_VOLUMES_RUN = "/run/losos-volumes";
          LOSOS_VOLUMES_ROOT = "/var/lib/losos-volumes";
          LOSOS_VOLUMES_ACCOUNTS = "/etc/losos/volume-accounts";
          # What the volumes of this box alone are encrypted with.
          LOSOS_RECOVERY_FILE = "/var/secrets/losos-recovery-code";
        };
        serviceConfig = {
          ExecStart = lib.getExe package;
          # Traversable, and no more, by the daemons' users. Each account's
          # volumes are in a folder in there that only its daemon may enter.
          RuntimeDirectory = "losos-volumes";
          RuntimeDirectoryMode = "0711";
          RuntimeDirectoryPreserve = true;
          StateDirectory = "losos-volumes";
          StateDirectoryMode = "0711";
          UMask = "0077";
          Restart = "always";
          RestartSec = 5;
          TimeoutStopSec = 120;
          # The kernel's disk and Docker's calls wait on this process: under
          # memory pressure it goes last.
          OOMScoreAdjust = -900;
          NoNewPrivileges = true;
          CapabilityBoundingSet = [
            "CAP_SYS_ADMIN"
            "CAP_CHOWN"
            "CAP_DAC_OVERRIDE"
            "CAP_FOWNER"
            # Writing the id map a volume is mounted with.
            "CAP_SETUID"
            "CAP_SETGID"
            # cryptsetup keeps a volume's key out of swap.
            "CAP_IPC_LOCK"
          ];
          RestrictAddressFamilies = [
            "AF_UNIX"
            "AF_NETLINK"
          ];
          IPAddressDeny = "any";
          LockPersonality = true;
          MemoryDenyWriteExecute = true;
          RestrictRealtime = true;
          RestrictSUIDSGID = true;
          SystemCallArchitectures = "native";
        };
      };
    }
    // lib.listToAttrs (map introduce (lib.attrNames daemons));
  };
}
