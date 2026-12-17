# The account a store service runs as (`runAs`), spliced into
# nix/tests/store-quadlets.nix. The owner-only box there refuses a record
# for `shared`; a second build with both sharing sides open runs a
# `shared` and a `kindashared` service as their own uids, in their own data
# domains, and still refuses an MCP that is not the owner's and an account
# that is not one of the three.
{ pkgs, lib }:

let
  account = name: uid: {
    inherit uid;
    isNormalUser = true;
    group = name;
  };
  sharing = pkgs.nixos {
    imports = [
      ../../modules/options.nix
      ../../modules/apps
      ../../modules/quadlets.nix
    ];
    users.users = {
      notshared = account "notshared" 1000;
      shared = account "shared" 1001;
      kindashared = account "kindashared" 1004;
    };
    users.groups = lib.genAttrs [ "notshared" "shared" "kindashared" ] (_: { });
    losos.store.enable = true;
    losos.sharingMyStorage = true;
    losos.cluster.enable = true;
    losos.sharingLocally = true;
  };
  sync = sharing.config.lososInternal.store.syncScript;
  service = id: runAs: ''
    { "id": "${id}", "kind": "service", "name": "Cache", "source": "dockerhub",
      "installRef": "docker.io/library/redis:7", "target": "box", "runAs": "${runAs}" }
  '';
in
{
  # On the owner-only box: a service for the mesh's account has no side to run on.
  records = ''
    cat > "$state/installed/svc-mesh.json" <<'JSON'
    ${service "svc-mesh" "shared"}
    JSON
  '';

  checks = ''
    [[ ! -e "$qdir/losos-store-service-svc-mesh.container" ]] \
      || { echo "FAIL: a closed side's service got a unit"; exit 1; }

    echo '=== both sharing sides open: one service each, run as their own account ==='
    side="$work/sides"
    mkdir -p "$side/store/installed" "$side/quadlets" "$side/traefik"
    cat > "$side/store/installed/svc-mesh.json" <<'JSON'
    ${service "svc-mesh" "shared"}
    JSON
    cat > "$side/store/installed/svc-local.json" <<'JSON'
    ${service "svc-local" "kindashared"}
    JSON
    cat > "$side/store/installed/svc-nobody.json" <<'JSON'
    ${service "svc-nobody" "nobody"}
    JSON
    cat > "$side/store/installed/mcp-mesh.json" <<'JSON'
    { "id": "mcp-mesh", "kind": "mcp", "name": "Mesh MCP", "source": "oci",
      "installRef": "ghcr.io/losos/mcp-echo:1", "target": "box", "runAs": "shared" }
    JSON
    LOSOS_STORE_DIR="$side/store" LOSOS_STORE_QUADLET_DIR="$side/quadlets" \
      LOSOS_STORE_TRAEFIK_DIR="$side/traefik" LOSOS_STORE_HOME_ROOT="$side/home" \
      ${sync}/bin/losos-store-sync
    [[ "$(find "$side/quadlets" -name '*.container' | wc -l)" == 2 ]] \
      || { echo "FAIL: expected the two sharing services alone"; ls "$side/quadlets"; exit 1; }
    for pair in svc-mesh:shared:1001 svc-local:kindashared:1004; do
      IFS=: read -r id user uid <<< "$pair"
      f="$side/quadlets/losos-store-service-$id.container"
      for line in "User=$uid:$uid" "User=$user" "Group=$user" "UserNS=keep-id" \
                  "XDG_RUNTIME_DIR=/run/user/$uid" "user@$uid.service" \
                  "Volume=$side/home/$user/data/store/$id:" "LoadCredential=store-values.env:"; do
        grep -Fq "$line" "$f" || { echo "FAIL: $f lacks $line"; cat "$f"; exit 1; }
      done
      if grep -Eq 'User=(notshared|1000)' "$f"; then echo "FAIL: $f runs as the owner"; exit 1; fi
    done
    [[ ! -e "$side/quadlets/losos-store-service-svc-nobody.container" ]] \
      || { echo "FAIL: an unknown account got a unit"; exit 1; }
    [[ ! -e "$side/quadlets/losos-store-mcp-mcp-mesh.container" ]] \
      || { echo "FAIL: an MCP ran as another account than the owner's"; exit 1; }
  '';
}
