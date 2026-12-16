# Start and stop one installed app as quadlets: one .container file per
# service of its shaped Compose project, generated into the system
# manager's quadlet path and started as units of their own. Each unit
# runs Podman rootless as the app's account (the record's `runAs`), so a
# boot times every container apart, each journal is one service's, and
# an update of one service restarts one unit.
{
  pkgs,
  lib,
  common,
  quadletText,
}:

let
  inherit (common)
    appUsers
    appUserStorage
    caseByUser
    heldDir
    podmanPkg
    podmanRoot
    quadletDir
    quadletService
    stateDir
    ;
  inputs = [
    podmanPkg
    pkgs.coreutils
    pkgs.findutils
    pkgs.jq
    pkgs.util-linux
    pkgs.systemd
  ];

  # The account, its store and a `podman_as` that runs Podman as it.
  asAccount = ''
    dir="''${LOSOS_APPS_DIR:-${stateDir}}/$release"
    runAs=$(jq -r '.runAs' "$dir/app.json" 2> /dev/null || echo notshared)
    uid=$(id -u "$runAs")
    home="${podmanRoot}/$runAs"
    storageConf=${appUserStorage (lib.head appUsers)}
    ${caseByUser "runAs" (u: "storageConf=${appUserStorage u}")}
    podman_as() {
      runuser -u "$runAs" -- env HOME="$home" XDG_RUNTIME_DIR="/run/user/$uid" \
        CONTAINERS_STORAGE_CONF="$storageConf" ${podmanPkg}/bin/podman "$@"
    }
  '';
in
{
  up = pkgs.writeShellApplication {
    name = "losos-podman-quadlet-up";
    runtimeInputs = inputs;
    text = ''
      release=''${1:?the name of the app}
      appPrefix="''${LOSOS_APP_PREFIX:-losos-app}"
      ${asAccount}
      # Root's own copy of the shaped project (losos-app-shape writes it
      # beside the user's). The project directory is the app user's, who
      # could rewrite its compose.json between the shaping and a boot.
      held="${heldDir}/$release"
      if [[ ! -f "$held/compose.json" ]]; then
        echo "losos-podman-quadlet-up: $release has not been shaped since root kept its own copy; reinstall it" >&2
        exit 1
      fi

      # Image archives from the Nix store: loaded once each, by name. The
      # markers live in the user's directory, so the user makes them.
      while read -r archive; do
        [[ -n "$archive" ]] || continue
        marker="$home/loaded/$(basename "$archive")"
        if [[ ! -e "$marker" ]]; then
          podman_as load --quiet --input "$archive"
          runuser -u "$runAs" -- touch "$marker" || true
        fi
      done < "$held/images.txt"

      # One .container file per service, from the shaped Compose project.
      qdir=${quadletDir}/$release
      rm -rf "$qdir"
      mkdir -p "$qdir"
      units=()
      for svc in $(jq -r '.services | keys[]' "$held/compose.json"); do
        if [[ ! "$svc" =~ ^[A-Za-z0-9][A-Za-z0-9_.-]{0,62}$ ]]; then
          echo "losos-podman-quadlet-up: the service name $svc cannot name a unit" >&2
          exit 1
        fi
        file="$qdir/losos-app-$release-$svc.container"
        jq --arg svc "$svc" '.services[$svc]' "$held/compose.json" \
          | jq -r --arg appPrefix "$appPrefix" --arg release "$release" --arg name "$svc" -f ${quadletText} > "$file"
        ${caseByUser "runAs" (u: ''cat ${quadletService u} >> "$file"'')}
        units+=("losos-app-$release-$svc.service")
      done

      # The generator makes the units; the start of each is its own, and
      # one that fails says so of itself.
      systemctl daemon-reload
      if ! systemctl start "''${units[@]}"; then
        echo "losos-podman-quadlet-up: the units did not all start" >&2
        for u in "''${units[@]}"; do
          systemctl is-failed "$u" > /dev/null 2>&1 || continue
          journalctl --unit "$u" --lines 20 --output cat >&2 || true
        done
        exit 1
      fi

      # A container that stops at once with an error is a failed start
      # the unit's notify may have passed: say which, and its last words.
      failed=0
      while read -r name state code; do
        if [[ "$state" == exited && "$code" != 0 ]]; then
          echo "losos-podman-quadlet-up: $name stopped with $code" >&2
          podman_as logs --tail 20 "$name" >&2 || true
          failed=1
        fi
      done < <(podman_as ps --all --filter "label=losos.app=$release" \
        --format '{{.Names}} {{.State}} {{.ExitCode}}')
      exit "$failed"
    '';
  };

  down = pkgs.writeShellApplication {
    name = "losos-podman-quadlet-down";
    runtimeInputs = inputs;
    text = ''
      release=''${1:?the name of the app}
      ${asAccount}
      qdir=${quadletDir}/$release
      if [[ -d "$qdir" ]]; then
        for f in "$qdir"/*.container; do
          [[ -e "$f" ]] || break
          systemctl stop "$(basename "$f" .container).service" || true
        done
      fi
      # What a half-made start left behind: every container of the app,
      # by its label.
      podman_as ps --all --quiet --filter "label=losos.app=$release" \
        | while read -r id; do podman_as rm --force --time 10 "$id" || true; done
    '';
  };
}
