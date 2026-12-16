# losos-apps, the job lososd runs as a `systemd-run` transient unit, one
# per app (`losos-app-<name>`): `install` shapes an app's Compose file and
# starts it as quadlets, `remove` takes it away. It reads the app and its
# account from the app's record and writes the outcome back to it.
#
# A transient unit, like a backup: lososd runs with ProtectHome=true, and
# the shaping makes the app's folders under /home/<user>/data. A unit
# started by PID 1 is outside that sandbox and outlives a lososd restart.
{
  pkgs,
  lib,
  config,
  common,
}:

let
  inherit (common)
    appsRepo
    builtinTaken
    heldDir
    kubeconfig
    localCluster
    pkg
    podmanHome
    podmanRoot
    quadletDir
    reservedArg
    stateDir
    traefikApi
    traefikDir
    ;
  repoFunctions = import ./job-repo.nix { inherit appsRepo podmanHome; };
in
pkgs.writeShellApplication {
  name = "losos-apps";
  runtimeInputs = [
    pkgs.kubectl
    pkgs.jq
    pkgs.yq-go
    pkgs.curl
    pkgs.coreutils
    pkgs.gnused
    pkgs.gnutar
    pkgs.gitMinimal
    pkgs.util-linux
    config.systemd.package
    pkg
  ];
  text = ''
    action=''${1:?install or remove}
    release=''${2:?the name of the app}
    dir="''${LOSOS_APPS_DIR:-${stateDir}}/$release"
    record="$dir/app.json"
    route_file="${traefikDir}/$release.yml"
    run_as=$(jq -r '.runAs' "$record")
    kind=$(jq -r '.kind // "chart"' "$record")
    unit="losos-podman-app@$release.service"
    report="$dir/render.json"

    # phase, message, app port (or "null")
    set_phase() {
      jq --arg phase "$1" --arg message "$2" --argjson port "''${3:-null}" '
        .phase = $phase
        | .message = (if $message == "" then null else $message end)
        | .updatedAt = (now | floor)
        | (if $port == null then . else .appPort = $port end)
      ' "$record" > "$record.tmp"
      chmod 600 "$record.tmp"
      mv "$record.tmp" "$record"
    }
    last_words() {
      sed -e '/^[[:space:]]*$/d' "$1" | tail -n 1 | cut -c 1-400
    }

    ${repoFunctions}

    # The LAN port opens once Traefik has the route: from the containers'
    # labels for a notshared app (notshared's Podman API), from a route
    # file for any other account's. A minute without it is a failure.
    write_route() {
      local port=$1 front
      front=$(jq -r '.frontPort' "$record")
      [[ "$port" =~ ^[0-9]+$ && "$front" =~ ^[0-9]+$ ]] || return 0
      jq -n --arg name "app-$release" --arg ep "port-$front" --arg url "http://127.0.0.1:$port" '{
        http: {
          routers: { ($name): { entryPoints: [$ep], rule: "PathPrefix(`/`)", middlewares: ["lan-only@file"], service: $name } },
          services: { ($name): { loadBalancer: { servers: [{ url: $url }] } } }
        }
      }' > "$route_file.tmp"
      chmod 644 "$route_file.tmp"
      mv "$route_file.tmp" "$route_file"
    }
    wait_route() {
      local provider="docker" port=$1
      [[ "$port" =~ ^[0-9]+$ ]] || return 0
      if [[ "$run_as" != notshared ]]; then
        provider="file"
        write_route "$port"
      fi
      for _ in $(seq 1 60); do
        curl -fsS -o /dev/null "${traefikApi}/api/http/routers/app-$release@$provider" && return 0
        sleep 1
      done
      set_phase failed "The app is installed, but the box could not open its port." "$port"
      exit 1
    }

    # Ports other apps listen on, so two cannot both claim one.
    taken=$(
      {
        for other in "''${LOSOS_APPS_DIR:-${stateDir}}"/*/app.json; do
          [[ -e "$other" ]] || continue
          jq -r --arg me "$release" \
            'select(.release != $me and .appPort != null) | "\(.appPort)=\(.release)"' "$other"
        done
        ${lib.concatMapStrings (p: "echo ${lib.escapeShellArg p}\n") builtinTaken}
      } | paste -sd, -
    )

    case "$action:$kind" in
      install:compose)
        echo "losos-apps: making $release from its compose file ($run_as)"
        rm -f "$report"
        front=$(jq -r '.frontPort // empty' "$record")
        mkdir -p "$dir/source/files"
        if ! yq -o=json -I=0 '.' "$dir/source/compose.yaml" 2> "$dir/shape.err" \
          | losos-app-shape --release="$release" --run-as="$run_as" --reserved="${reservedArg}" \
            --taken="$taken" --report="$report" ''${front:+--front-port="$front"} \
            --source "$dir/source/files" 2>> "$dir/shape.err"; then
          cat "$dir/shape.err" >&2
          if [[ -e "$report" ]] && jq -e '.ok == false' "$report" > /dev/null; then
            set_phase failed "$(jq -r '.refusal' "$report")"
          else
            set_phase failed "The app could not be made ready: $(last_words "$dir/shape.err")"
          fi
          exit 1
        fi
        echo "losos-apps: starting $release"
        if ! systemctl restart "$unit"; then
          journalctl --unit "$unit" --lines 20 --output cat >&2 || true
          set_phase failed "The app did not start. Its last words are in the job log."
          exit 1
        fi
        port=$(jq '.port // null' "$report")
        wait_route "$port"
        [[ "$run_as" == notshared ]] && { repo_store || echo "losos-apps: $release runs, but is not in the apps repo" >&2; }
        set_phase running "" "$port"
        echo "losos-apps: $release is running"
        ;;

      install:chart)
        set_phase failed "This app came from a chart, which this box no longer installs. Remove it and install it from the store."
        exit 1
        ;;

      remove:*)
        echo "losos-apps: removing $release"
        if ! systemctl stop "$unit"; then
          set_phase failed "The app did not stop. Try again."
          exit 1
        fi
        # A chart installed into the box's own cluster before apps ran on
        # Podman alone: its namespace holds all of it, Helm's record too.
        ${lib.optionalString localCluster ''
          if [[ "$kind" == chart && -r ${kubeconfig} ]]; then
            KUBECONFIG=${kubeconfig} kubectl delete namespace "losos-app-$release" --ignore-not-found --wait=false || true
          fi
        ''}
        # The app user's folder: only they delete it, so no link aims root's rm.
        runuser -u "$run_as" -- rm -rf "${podmanRoot}/$run_as/projects/$release" || true
        rm -rf "${heldDir}/$release" "${quadletDir}/$release" "$route_file"
        systemctl daemon-reload
        if [[ -d ${appsRepo}/$release ]]; then
          as_owner rm -rf "${appsRepo}/$release"
          repo_commit "Remove $release" || true
        fi
        # The record goes; the app's files stay in the user's data domain.
        rm -rf "$dir"
        echo "losos-apps: $release removed"
        ;;

      *)
        echo "losos-apps: unknown action $action" >&2
        exit 2
        ;;
    esac
  '';
}
