# One store service on its account's rootless Docker (modules/docker.nix),
# called by losos-store-sync (modules/quadlets.nix) for every `service`
# record store/record.jq accepted. A store MCP stays a Podman quadlet.
#
#   losos-store-docker-service RECORD ACCOUNT DATA ENVFILE UNITFILE ROUTEFILE
#
# RECORD is the normalised record, ACCOUNT the open account it runs as,
# DATA the install's folder in that account's data domain, ENVFILE its
# credential file. It writes the unit (store/docker-unit.jq) and, when the
# service has a LAN port, its Traefik route, as an app's is.
#
# The account keeps its 0700 home. Its docker-<account> user gets an ACL:
# search (no read) on the folders from the home down to DATA, read and write on DATA, so the
# container (whose root is docker-<account>) can use it, and a default ACL
# that leaves what the container writes readable by the account.
{ pkgs }:

pkgs.writeShellScriptBin "losos-store-docker-service" ''
  set -euo pipefail
  record="$1" account="$2" data="$3" envFile="$4" unitFile="$5" route="$6"
  dry="''${LOSOS_STORE_DRY_RUN:-0}"
  homeRoot="''${LOSOS_STORE_HOME_ROOT:-/home}"
  daemon="docker-$account"

  if [[ "$dry" != 1 ]]; then
    # Search on each folder above DATA, up to and with the account's home.
    dir=$( ${pkgs.coreutils}/bin/dirname "$data")
    while [[ "$dir" == "$homeRoot/$account" || "$dir" == "$homeRoot/$account/"* ]]; do
      ${pkgs.acl}/bin/setfacl -m "u:$daemon:x" "$dir"
      dir=$( ${pkgs.coreutils}/bin/dirname "$dir")
    done
    ${pkgs.acl}/bin/setfacl -m "u:$daemon:rwx,d:u:$daemon:rwx,d:u:$account:rwx" "$data"
  fi

  ${pkgs.jq}/bin/jq -r --arg account "$account" --arg data "$data" --arg env "$envFile" \
    --arg docker "${pkgs.docker-client}/bin/docker" \
    -f ${./docker-unit.jq} "$record" > "$unitFile.tmp"
  ${pkgs.coreutils}/bin/chmod 0644 "$unitFile.tmp"
  ${pkgs.coreutils}/bin/mv -f "$unitFile.tmp" "$unitFile"

  # A service's LAN port is opened the way an app's is: a Traefik route file
  # behind the same lan-only middleware, on a port of the apps' range.
  front=$( ${pkgs.jq}/bin/jq -r '.frontPort // empty' "$record")
  port=$( ${pkgs.jq}/bin/jq -r '.port // empty' "$record")
  id=$( ${pkgs.jq}/bin/jq -r .id "$record")
  if [[ -n "$front" && -n "$port" ]]; then
    ${pkgs.jq}/bin/jq -n --arg name "losos-store-$id" --arg ep "port-$front" --arg url "http://127.0.0.1:$port" '{
      http: {
        routers: { ($name): {
          entryPoints: [$ep], rule: "PathPrefix(`/`)",
          middlewares: ["lan-only@file"], service: $name
        } },
        services: { ($name): { loadBalancer: { servers: [{ url: $url }] } } }
      }
    }' > "$route.tmp"
    ${pkgs.coreutils}/bin/chmod 0644 "$route.tmp"
    ${pkgs.coreutils}/bin/mv -f "$route.tmp" "$route"
  else
    ${pkgs.coreutils}/bin/rm -f "$route"
  fi
''
