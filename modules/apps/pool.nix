# Where the owner's apps and store services keep their files: in the pool,
# the storage several boxes make up together (modules/volumes.nix), when there
# is one, and on this box when there is none.
#
# WHAT IT IS. One volume per app, in three copies, over the folder the app
# always had (/home/notshared/data/...). The app still runs on this box and
# nothing about its stack changes. This box encrypts the volume, so the
# boxes with the other copies hold data they cannot read.
#
#   pool/names.sh   which app, what is noted of it, the volume driver
#   pool/mounts.sh  the volume over the folder, and what mends it
#   pool/moves.sh   an app's files into its volume, and back home
#   pool/main.sh    the actions
#
# WHEN. A new app starts there if three boxes that share are in reach
# (`prepare`, from the jobs that install one). `tend` moves the ones that
# were here before. A system without the volume driver brings every app's
# files home first, and is not switched to while one cannot be.
#
# IF BOXES ARE GONE. With one of three away the app goes on. With two away
# its writes wait, and it stops until one is back.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  live = config.lososInternal.volumes && config.losos.apps.pool;
  tool = pkgs.writeShellApplication {
    name = "losos-app-pool";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.curl
      pkgs.gnugrep
      pkgs.jq
      pkgs.rsync
      pkgs.util-linux
      config.lososInternal.stacks.deploy
    ];
    # `a && b || c` is meant as it reads: c when either fails.
    excludeShellChecks = [ "SC2015" ];
    text = ''
      appsRoot=/home/notshared/data/apps
      storeRoot=${lib.escapeShellArg config.losos.store.dataDir}
      codeFile=/var/secrets/losos-recovery-code
      enabled=${if live then "1" else "0"}
      volumesBin=${if live then lib.getExe config.losos.docker.volumes.package else "false"}
      # This tool takes the lock losos-stack would wait for.
      export LOSOS_STACK_HELD=1
    ''
    + lib.concatMapStringsSep "\n" builtins.readFile [
      ./pool/names.sh
      ./pool/mounts.sh
      ./pool/moves.sh
      ./pool/main.sh
    ];
  };
in
{
  options.lososInternal.appPool = {
    tool = lib.mkOption {
      type = lib.types.package;
      internal = true;
      default = tool;
      description = "losos-app-pool, which keeps the files of the owner's apps in the pool.";
    };
    hold = lib.mkOption {
      type = lib.types.functionTo lib.types.str;
      internal = true;
      default = key: ''
        mkdir -p /run/losos-app-pool
        exec 7> "/run/losos-app-pool/${key}.lock"
        flock 7
        export LOSOS_STACK_HELD=1
      '';
      description = "Lines of a script that keep the app `key` from moving until the script ends.";
    };
  };

  config = lib.mkIf config.losos.docker.enable (
    lib.mkMerge [
      { systemd.tmpfiles.rules = [ "d /var/lib/losos-app-pool 0700 root root -" ]; }

      (lib.mkIf (!live) {
        system.preSwitchChecks.losos-app-pool = ''
          case "''${2:-}" in
          switch | test | boot)
            # No `compgen`: the bash of these checks has none.
            for phase in /var/lib/losos-app-pool/*/phase; do
              [[ -e "$phase" ]] || continue
              ${lib.getExe tool} home
              break
            done
            ;;
          esac
        '';
      })

      (lib.mkIf live {
        systemd.services = {
          losos-app-pool = {
            description = "The apps' files in the pool";
            wantedBy = [ "multi-user.target" ];
            after = [ "losos-volumes.service" ];
            wants = [ "losos-volumes.service" ];
            before = [ "losos-docker-notshared.service" ];
            # Its mounts go with the volume driver's.
            partOf = [ "losos-volumes.service" ];
            restartIfChanged = false;
            serviceConfig = {
              Type = "oneshot";
              RemainAfterExit = true;
              ExecStart = "-${lib.getExe tool} mount";
              ExecStop = "${lib.getExe tool} unmount";
            };
          };
          losos-app-pool-tend = {
            description = "Move the apps' files into the pool and keep them there";
            wantedBy = [ "multi-user.target" ];
            after = [
              "losos-app-pool.service"
              "losos-docker-notshared.service"
            ];
            serviceConfig = {
              ExecStart = "${lib.getExe tool} tend";
              Restart = "always";
              RestartSec = 60;
              Nice = 10;
              IOSchedulingClass = "idle";
            };
          };
        };
      })
    ]
  );
}
