# Apps installed before they ran on Docker: rootless Podman quadlets of the
# account itself. At the first boot (or switch) into this version each one
# is stopped and installed again from the Compose file the box kept, as the
# stack the job makes of it today. Its data folders are handed over by the
# shaping (backend/src/compose/on_disk.rs). A box without such an app does
# nothing here.
{
  pkgs,
  lib,
  config,
  ...
}:
let
  common = import ./common.nix { inherit pkgs lib config; };
  inherit (common) enabled stateDir;
  job = import ./job.nix {
    inherit
      pkgs
      lib
      config
      common
      ;
  };
in
{
  config = lib.mkIf enabled {
    systemd.services.losos-apps-from-podman = {
      description = "Move apps from Podman to Docker";
      wantedBy = [ "multi-user.target" ];
      wants = [ "network-online.target" ];
      after = [
        "network-online.target"
        "losos-docker-notshared.service"
        "losos-traefik.service"
      ];
      unitConfig.ConditionPathExists = "/var/lib/losos-podman/held";
      path = [
        pkgs.jq
        pkgs.util-linux
        config.systemd.package
      ];
      serviceConfig = {
        Type = "oneshot";
        # Images come from the network again, one app after another.
        TimeoutStartSec = "infinity";
      };
      script = ''
        systemctl stop 'losos-app-*-*.service' || true
        rm -rf /etc/containers/systemd/losos-apps
        systemctl daemon-reload
        left=0
        for held in /var/lib/losos-podman/held/*/; do
          [[ -d "$held" ]] || continue
          release=$(basename "$held")
          record="${stateDir}/$release/app.json"
          if [[ "$(jq -r .kind "$record" 2> /dev/null)" == compose ]]; then
            echo "moving $release to Docker"
            if ! ${lib.getExe job} install "$release"; then
              left=1
              continue
            fi
            account=$(jq -r .runAs "$record")
            # The project belonged to the account, which could have put a
            # link in its place: the account deletes it.
            runuser -u "$account" -- rm -rf "/var/lib/losos-podman/''${account:?}/projects/''${release:?}" || true
          fi
          rm -rf "/var/lib/losos-podman/held/''${release:?}"
        done
        [[ "$left" == 1 ]] || rm -rf /var/lib/losos-podman/held
        exit "$left"
      '';
    };
  };
}
