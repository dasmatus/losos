# One store service as a stack for losos-stack (modules/stacks.nix), written
# by losos-store-sync (modules/quadlets.nix) for every `service` record
# store/record.jq accepted. A store MCP stays a Podman quadlet.
#
#   losos-store-service-stack RECORD ACCOUNT DATA HELD ROUTEFILE OWN
#
# RECORD is the normalised record, ACCOUNT the open account it runs as,
# DATA the install's folder in that account's data domain, HELD the stack's
# folder, which only root opens. It writes HELD/next when the record asks for
# something else than what runs, and says `changed` then, or `waiting` when
# that is on its way already. ROUTEFILE is where the Traefik route of a
# service with a LAN port goes, which waits in HELD/next with the rest. OWN is
# the folder of the Compose file an administrator wrote for it, or empty; one
# the box refuses changes nothing, and the last line on stderr says why.
#
# The account keeps its 0700 home. Its docker-<account> user gets an ACL:
# search (no read) on the folders from the home down to DATA, read and write
# on DATA, and a default ACL that leaves what the container writes readable
# by the account. An image that runs as a user of its own (a database) writes
# there as a sub-id, so DATA itself is open; the folders above it are not.
{
  pkgs,
  lib,
  config,
}:

let
  apps = import ../apps/common.nix { inherit pkgs lib config; };
  settings = ''
    appsDir="''${LOSOS_APPS_DIR:-${apps.stateDir}}"
    storeFile="''${LOSOS_STORE_DIR:-${config.losos.store.stateDir}}/store.json"
    reserved=${lib.escapeShellArg apps.reservedArg}
    builtinTaken=${lib.escapeShellArg (lib.concatStringsSep "," apps.builtinTaken)}
  '';
in
pkgs.writeShellApplication {
  name = "losos-store-service-stack";
  runtimeInputs = [
    pkgs.acl
    pkgs.coreutils
    pkgs.diffutils
    pkgs.jq
    pkgs.util-linux
    pkgs.yq-go
  ]
  ++ lib.optional (apps.pkg != null) apps.pkg;
  text = settings + lib.concatMapStrings builtins.readFile [
    ./first-files.sh
    ./made-secret.sh
    ./service-compose.sh
    ../apps/taken-ports.sh
  ] + ''
    record="$1" account="$2" data="$3" held="$4" route="$5" own="$6"
    homeRoot="''${LOSOS_STORE_HOME_ROOT:-/home}"
    daemon="docker-$account"
    id=$(jq -r .id "$record")
    made_secret "$held"
    traits=$(jq -c --rawfile made "$held/made" --argjson listed "$(< ${../../backend/store-core/data/services.json})" \
      -f ${./image-traits.jq} "$record")

    daemonUid=$(id -u)
    if [[ "''${LOSOS_STORE_DRY_RUN:-0}" != 1 ]]; then
      daemonUid=$(id -u "$daemon")
      # Search on each folder above DATA, up to and with the account's home.
      dir=$(dirname "$data")
      while [[ "$dir" == "$homeRoot/$account" || "$dir" == "$homeRoot/$account/"* ]]; do
        setfacl -m "u:$daemon:x" "$dir"
        dir=$(dirname "$dir")
      done
      [[ -z "$own" && "$(jq -r .user <<< "$traits")" == null ]] || chmod 0777 "$data"
      setfacl -m "u:$daemon:rwx,d:u:$daemon:rwx,d:u:$account:rwx" "$data"
      first_files "$record" "$data" ${./home-assistant.yaml}
    fi

    umask 077
    mkdir -p "$held"
    rm -rf "$held/draft"
    stores_compose "$record" "$traits" ${./service-compose.jq} "$held"
    port=$(jq -r '.port // empty' "$record")
    if [[ -n "$own" ]]; then
      port=$(own_stack "$id" "$account" "$data" "$held" "$own" "$daemonUid")
    else
      mkdir "$held/draft"
      names='{}'
      while read -r key; do
        jq -j --arg key "$key" '.env[$key] | tostring' "$record" > "$held/draft/secret-$key"
        hash=$(sha256sum "$held/draft/secret-$key" | cut -c 1-16)
        names=$(jq -c --arg key "$key" --arg name "$(printf '%s' "store-$id" | cut -c 1-44)-s-$hash" \
          '.[$key] = $name' <<< "$names")
      done < <(jq -r '.secrets[]' <<< "$traits")
      jq --argjson traits "$traits" --argjson names "$names" --arg data "$data" \
        -f ${./service-stack.jq} "$record" > "$held/draft/stack.json"
      jq -r '"\(.image) - missing"' "$record" > "$held/draft/images.txt"
      : > "$held/draft/archives.txt"
    fi
    # A service's LAN port is opened the way an app's is: a Traefik route file
    # behind the same lan-only middleware, on a port of the apps' range. It
    # goes to its place once the stack works (modules/stacks/keep.sh).
    front=$(jq -r '.frontPort // empty' "$record")
    printf '%s\n' "$route" > "$held/draft/route-file"
    : > "$held/draft/route"
    if [[ -n "$front" && -n "$port" ]]; then
      jq -n --arg name "losos-store-$id" --arg ep "port-$front" --arg url "http://127.0.0.1:$port" '{
        http: {
          routers: { ($name): {
            entryPoints: [$ep], rule: "PathPrefix(`/`)",
            middlewares: ["lan-only@file"], service: $name
          } },
          services: { ($name): { loadBalancer: { servers: [{ url: $url }] } } }
        }
      }' > "$held/draft/route"
    fi
    cat "$held/draft/stack.json" "$held/draft/route" | sha256sum > "$held/draft/asked"
    # A deploy may be running: it reads `work`, which stays as it is, and
    # takes `next` under this lock (modules/stacks/keep.sh).
    same() { cmp -s "$held/draft/asked" "$held/$1/asked"; }
    exec 8> "$(dirname "$held")/.lock"
    flock 8
    if same next || { [[ ! -e "$held/next" ]] && same work; }; then
      rm -rf "$held/draft"
      echo waiting
    elif [[ ! -e "$held/work" ]] && same current; then
      rm -rf "$held/draft" "$held/next"
    else
      rm -rf "$held/next"
      mv "$held/draft" "$held/next"
      echo changed
    fi
    exec 8>&-
  '';
}
