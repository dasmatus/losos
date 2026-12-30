# losos-apps, the job lososd runs as a `systemd-run` transient unit, one
# per app (`losos-app-<name>`): `install` shapes an app's Compose file and
# deploys it as a stack, `remove` takes it away. It reads the app and its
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
    deploy
    pkg
    repoHome
    reservedArg
    stateDir
    traefikApi
    traefikDir
    ;
  repoFunctions = import ./job-repo.nix { inherit appsRepo repoHome; };
in
pkgs.writeShellApplication {
  name = "losos-apps";
  runtimeInputs = [
    pkgs.jq
    pkgs.yq-go
    pkgs.curl
    pkgs.coreutils
    pkgs.gnused
    pkgs.gnutar
    pkgs.gitMinimal
    pkgs.util-linux
    pkg
    deploy
  ];
  text = ''
    action=''${1:?install or remove}
    release=''${2:?the name of the app}
    dir="''${LOSOS_APPS_DIR:-${stateDir}}/$release"
    record="$dir/app.json"
    route_file="${traefikDir}/$release.yml"
    run_as=$(jq -r '.runAs' "$record")
    kind=$(jq -r '.kind // "chart"' "$record")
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

    # The LAN port opens once Traefik has read the app's route file. A
    # minute without it is a failure.
    write_route() {
      local port=$1 front
      front=$(jq -r '.frontPort' "$record")
      if [[ ! "$port" =~ ^[0-9]+$ || ! "$front" =~ ^[0-9]+$ ]]; then
        rm -f "$route_file"
        return 0
      fi
      jq -n --arg name "app-$release" --arg ep "port-$front" --arg url "http://127.0.0.1:$port" '{
        http: {
          routers: { ($name): { entryPoints: [$ep], rule: "PathPrefix(`/`)", middlewares: ["lan-only@file"], service: $name } },
          services: { ($name): { loadBalancer: { servers: [{ url: $url }] } } }
        }
      }' > "$route_file.tmp"
      chmod 644 "$route_file.tmp"
      mv "$route_file.tmp" "$route_file"
      for _ in $(seq 1 60); do
        curl -fsS -o /dev/null "${traefikApi}/api/http/routers/app-$release@file" && return 0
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
        # A store service's page (backend/store-core/src/page.rs).
        services="''${LOSOS_STORE_DIR:-/var/lib/losos/store}/store.json"
        [[ ! -e "$services" ]] || jq -r '(.installed // [])[]
          | select(.kind == "service" and (.values.port | type) == "number")
          | "\(.values.port)=\(.name | gsub("[,=]"; " "))"' "$services"
        ${lib.concatMapStrings (p: "echo ${lib.escapeShellArg p}\n") builtinTaken}
      } | paste -sd, -
    )

    case "$action:$kind" in
      install:compose)
        echo "losos-apps: making $release from its compose file ($run_as)"
        rm -f "$report"
        mkdir -p "$dir/source/files"
        if ! yq -o=json -I=0 '.' "$dir/source/compose.yaml" 2> "$dir/shape.err" \
          | losos-app-shape --release="$release" --run-as="$run_as" --reserved="${reservedArg}" \
            --taken="$taken" --report="$report" --daemon-uid="$(id -u "docker-$run_as")" \
            --source "$dir/source/files" 2>> "$dir/shape.err"; then
          cat "$dir/shape.err" >&2
          if [[ -e "$report" ]] && jq -e '.ok == false' "$report" > /dev/null; then
            set_phase failed "$(jq -r '.refusal' "$report")"
          else
            set_phase failed "The app could not be made ready: $(last_words "$dir/shape.err")"
          fi
          exit 1
        fi
        echo "losos-apps: deploying $release"
        port=$(jq '.port // null' "$report")
        if ! losos-stack up "$run_as" "app-$release" "''${port#null}" 2> >(tee "$dir/deploy.err" >&2); then
          set_phase failed "$(last_words "$dir/deploy.err" | sed 's/^losos-stack: //')"
          exit 1
        fi
        write_route "$port"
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
        # A chart of the box's old Kubernetes is only a record by now.
        if [[ "$kind" != chart ]] && ! losos-stack down "$run_as" "app-$release"; then
          set_phase failed "The app did not stop. Try again."
          exit 1
        fi
        rm -f "$route_file"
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
