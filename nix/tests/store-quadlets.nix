# A unit test for modules/quadlets.nix's store half: the exact sync script
# the appliance runs, driven against fixtures on disk. No VM, no KVM, no
# image pulls — what is under test is the translation of store records into
# quadlet units and the refusal of records that would escalate.
#
# It proves, with the real generator and the real rootless stub:
#
#   1. one installed MCP produces exactly one .container unit;
#   2. one installed Docker Hub service produces a SEPARATE unit, whose
#      image is the service's and whose LAN route goes through Traefik's
#      lan-only middleware;
#   3. every unit carries the app invariants: host network, keep-id, the
#      unprivileged uid, no new privileges, no capabilities, and volumes
#      only under the user's data directory;
#   4. secrets from `values` are in a 0600 credential file loaded with
#      LoadCredential, never in the unit;
#   5. a group-writable record and a record that asks for root, a
#      capability, a host path or cluster credentials are both refused, and
#      neither produces a unit;
#   6. adding and removing a record adds and removes exactly one unit.
{ pkgs }:

let
  machine = pkgs.nixos {
    imports = [
      ../../modules/options.nix
      ../../modules/apps.nix
      ../../modules/quadlets.nix
    ];
    users.users.notshared = {
      uid = 1000;
      isNormalUser = true;
      group = "notshared";
    };
    users.groups.notshared.gid = 1000;
    losos.store.enable = true;
  };
  cfg = machine.config;
  sync = cfg.lososInternal.store.syncScript;
in

pkgs.runCommand "losos-store-quadlets-test"
  {
    nativeBuildInputs = with pkgs; [
      bash
      coreutils
      findutils
      gnused
      jq
    ];
  }
  ''
    set -euo pipefail
    work="$(mktemp -d)"
    state="$work/store"
    qdir="$work/quadlets"
    mkdir -p "$state/installed" "$qdir" "$work/traefik"

    export LOSOS_STORE_DIR="$state"
    export LOSOS_STORE_QUADLET_DIR="$qdir"
    export LOSOS_STORE_DATA_DIR="$work/data"
    export LOSOS_STORE_TRAEFIK_DIR="$work/traefik"
    export LOSOS_STORE_DRY_RUN=1
    export LOSOS_STORE_SOCKET_DIR="$work/run"
    # A build runs as a build user, not uid 0; make the ownership check use
    # that uid so the fixtures are trusted. The refusal cases below test the
    # mode and the contents instead.
    export LOSOS_STORE_TRUST_UID="$(id -u)"

    cat > "$state/store.json" <<'JSON'
    { "installed": [
        { "id": "mcp-search" },
        { "id": "svc-notes" },
        { "id": "evil-install" },
        { "id": "evil-escalate" },
        { "id": "ins-0000000000000001" },
        { "id": "ins-0000000000000002" }
      ],
      "shares": [] }
    JSON

    cat > "$state/installed/mcp-search.json" <<'JSON'
    { "id": "mcp-search", "kind": "mcp", "name": "Filesystem search",
      "source": "npm", "installRef": "@modelcontextprotocol/server-filesystem@2025.4.1",
      "target": "assistant", "assistantSlug": "losos",
      "values": {
        "transport": "stdio",
        "command": ["mcp-server-filesystem", "/home/notshared/data/store/mcp-search"],
        "API_TOKEN": "swordfish"
      } }
    JSON

    cat > "$state/installed/svc-notes.json" <<'JSON'
    { "id": "svc-notes", "kind": "service", "name": "Notes",
      "source": "dockerhub", "installRef": "docker.io/library/nginx:1.27-alpine",
      "target": "box",
      "values": { "port": 8080, "frontPort": 30050, "DB_PASSWORD": "hunter2" } }
    JSON

    # Unprivileged-install case 1: the file is group-writable, so an account
    # in that group could replace it after validation.
    cat > "$state/installed/evil-install.json" <<'JSON'
    { "id": "evil-install", "kind": "mcp", "name": "Evil", "source": "oci",
      "installRef": "docker.io/library/alpine:3.21", "target": "box" }
    JSON
    chmod 0664 "$state/installed/evil-install.json"

    # Unprivileged-install case 2: root-owned and readable, but asks for
    # everything the shaper forbids.
    cat > "$state/installed/evil-escalate.json" <<'JSON'
    { "id": "evil-escalate", "kind": "mcp", "name": "Evil", "source": "oci",
      "installRef": "docker.io/library/alpine:3.21", "target": "box",
      "runAs": "root", "uid": 0, "privileged": true, "cap_add": ["NET_ADMIN"],
      "volumes": ["/etc:/host-etc"], "devices": ["/dev/sda"],
      "values": {
        "command": ["sh", "-c", "id > /tmp/pwned"],
        "KUBECONFIG": "/etc/rancher/k3s/k3s.yaml"
      } }
    JSON
    chmod 0644 "$state/installed/evil-escalate.json"

    # Two records exactly as lososd's store::cmd_install writes them: the
    # catalogue's display source and install reference, and the runtime,
    # package and command it resolved (backend/src/store.rs, launch_of).
    cat > "$state/installed/ins-0000000000000001.json" <<'JSON'
    { "id": "ins-0000000000000001", "itemId": "mcp:curated:sequential-thinking",
      "kind": "mcp", "name": "sequential-thinking", "source": "MCPHub",
      "publisher": "Model Context Protocol",
      "installRef": "npm:@modelcontextprotocol/server-sequential-thinking",
      "target": "assistant", "assistantSlug": "losos",
      "installedAt": "2026-12-13T21:00:00Z",
      "runtime": "npm", "package": "@modelcontextprotocol/server-sequential-thinking",
      "command": ["mcp-server-sequential-thinking"] }
    JSON
    cat > "$state/installed/ins-0000000000000002.json" <<'JSON'
    { "id": "ins-0000000000000002", "itemId": "service:dockerhub:bitnami:redis",
      "kind": "service", "name": "redis", "source": "Docker Hub", "publisher": "bitnami",
      "installRef": "bitnami/redis:latest", "target": "box",
      "installedAt": "2026-12-13T21:00:00Z",
      "runtime": "dockerhub", "package": "docker.io/bitnami/redis:latest" }
    JSON

    echo '=== sync 1: two MCPs, two services, two refusals ==='
    ${sync}/bin/losos-store-sync
    count() { find "$qdir" -maxdepth 1 -name '*.container' | wc -l; }
    [[ "$(count)" == 4 ]] || { echo "FAIL: expected 4 units, got $(count)"; exit 1; }
    lmcp="$qdir/losos-store-mcp-ins-0000000000000001.container"
    lsvc="$qdir/losos-store-service-ins-0000000000000002.container"
    [[ -e "$lmcp" ]] || { echo "FAIL: lososd's MCP record got no unit"; exit 1; }
    [[ -e "$lsvc" ]] || { echo "FAIL: lososd's service record got no unit"; exit 1; }
    grep -Fq 'Image=docker.io/bitnami/redis:latest' "$lsvc" || { echo "FAIL: lososd's service image"; exit 1; }
    grep -Fq 'Image=${cfg.losos.store.mcpRuntimes.npm}' "$lmcp" || { echo "FAIL: lososd's MCP runtime image"; exit 1; }
    launcher="$state/launchers/ins-0000000000000001/entry.sh"
    grep -Fxq "exec npm exec --yes --package='@modelcontextprotocol/server-sequential-thinking' -- 'mcp-server-sequential-thinking'" "$launcher" \
      || { echo "FAIL: npm launcher is not one exec"; cat "$launcher"; exit 1; }
    jq -e --arg sock "$work/run/ins-0000000000000001/mcp.sock" \
      '.target == "assistant" and .assistantSlug == "losos"
       and .registry.transport.args == ["-", "UNIX-CONNECT:\($sock)"]
       and .registry.display == "sequential-thinking"' \
      "$state/mcp/ins-0000000000000001.json" > /dev/null \
      || { echo "FAIL: lososd's MCP manifest"; cat "$state/mcp/ins-0000000000000001.json"; exit 1; }
    [[ -e "$qdir/losos-store-mcp-mcp-search.container" ]] || { echo "FAIL: MCP unit missing"; exit 1; }
    [[ -e "$qdir/losos-store-service-svc-notes.container" ]] || { echo "FAIL: service unit missing"; exit 1; }
    [[ ! -e "$qdir/losos-store-mcp-evil-install.container" ]] || { echo "FAIL: writable record got a unit"; exit 1; }
    [[ ! -e "$qdir/losos-store-mcp-evil-escalate.container" ]] || { echo "FAIL: escalation record got a unit"; exit 1; }

    mcp="$qdir/losos-store-mcp-mcp-search.container"
    svc="$qdir/losos-store-service-svc-notes.container"
    for f in "$mcp" "$svc"; do
      for line in 'Network=host' 'UserNS=keep-id' 'User=1000:1000' \
                   'NoNewPrivileges=true' 'CapabilityBoundingSet=' \
                   'LoadCredential=store-values.env:' 'EnvironmentFile=%d/store-values.env'; do
        grep -Fq "$line" "$f" || { echo "FAIL: $f lacks $line"; exit 1; }
      done
      if grep -Eqi 'rancher|kubeconfig|serviceaccount|privileged|cap_add|/etc:|/tmp/pwned' "$f"; then
        echo "FAIL: $f carries an escalation directive"; exit 1
      fi
      if grep -Fq 'swordfish' "$f" || grep -Fq 'hunter2' "$f"; then
        echo "FAIL: $f carries a secret"; exit 1
      fi
      grep -Fq "Volume=$work/data/" "$f" || { echo "FAIL: $f has no data volume"; exit 1; }
    done
    grep -Fq 'ContainerName=losos-store-mcp-mcp-search' "$mcp" || { echo "FAIL: MCP container name"; exit 1; }
    grep -Fq 'Image=${cfg.losos.store.mcpRuntimes.npm}' "$mcp" || { echo "FAIL: MCP runtime image"; exit 1; }
    grep -Fq 'ContainerName=losos-store-service-svc-notes' "$svc" || { echo "FAIL: service container name"; exit 1; }
    grep -Fq 'Image=docker.io/library/nginx:1.27-alpine' "$svc" || { echo "FAIL: service image"; exit 1; }
    [[ "$(grep -c '^\[Container\]' "$mcp")" == 1 ]] || { echo "FAIL: MCP is not one container"; exit 1; }
    [[ "$(grep -c '^\[Container\]' "$svc")" == 1 ]] || { echo "FAIL: service is not one container"; exit 1; }

    [[ "$(stat -c %a "$state/credentials/mcp-search/env")" == 600 ]] || { echo "FAIL: credential mode"; exit 1; }
    grep -Fq 'API_TOKEN=swordfish' "$state/credentials/mcp-search/env" || { echo "FAIL: secret not in credential file"; exit 1; }
    grep -Fq 'DB_PASSWORD=hunter2' "$state/credentials/svc-notes/env" || { echo "FAIL: service secret not in credential file"; exit 1; }
    jq -e '.unit == "losos-store-mcp-mcp-search.service" and .registry.transport.type == "stdio"
           and .registry.transport.command == "${pkgs.socat}/bin/socat"
           and (.registry | tostring | contains("swordfish") | not)' \
      "$state/mcp/mcp-search.json" > /dev/null || { echo "FAIL: MCP discovery manifest"; exit 1; }
    jq -e '.http.routers["losos-store-svc-notes"].middlewares == ["lan-only@file"]' \
      "$work/traefik/losos-store-svc-notes.yml" > /dev/null \
      || { echo "FAIL: service route is not LAN-only"; exit 1; }

    echo '=== sync 2: add one MCP, get one more unit ==='
    cat > "$state/store.json" <<'JSON'
    { "installed": [{ "id": "mcp-search" }, { "id": "svc-notes" }, { "id": "mcp-echo" },
        { "id": "ins-0000000000000001" }, { "id": "ins-0000000000000002" }], "shares": [] }
    JSON
    cat > "$state/installed/mcp-echo.json" <<'JSON'
    { "id": "mcp-echo", "kind": "mcp", "name": "Echo", "source": "oci",
      "installRef": "ghcr.io/losos/mcp-echo:1", "target": "box",
      "values": { "transport": "http", "port": 30101 } }
    JSON
    ${sync}/bin/losos-store-sync
    [[ "$(count)" == 5 ]] || { echo "FAIL: expected 5 units, got $(count)"; exit 1; }
    [[ -e "$qdir/losos-store-mcp-mcp-echo.container" ]] || { echo "FAIL: added MCP has no unit"; exit 1; }
    grep -Fq 'Image=ghcr.io/losos/mcp-echo:1' "$qdir/losos-store-mcp-mcp-echo.container" \
      || { echo "FAIL: OCI MCP image"; exit 1; }

    echo '=== sync 3: remove it again ==='
    cat > "$state/store.json" <<'JSON'
    { "installed": [{ "id": "mcp-search" }, { "id": "svc-notes" },
        { "id": "ins-0000000000000001" }, { "id": "ins-0000000000000002" }], "shares": [] }
    JSON
    rm "$state/installed/mcp-echo.json"
    ${sync}/bin/losos-store-sync
    [[ "$(count)" == 4 ]] || { echo "FAIL: expected 4 units after removal, got $(count)"; exit 1; }
    [[ ! -e "$qdir/losos-store-mcp-mcp-echo.container" ]] || { echo "FAIL: removed unit still there"; exit 1; }

    {
      echo "targeted store quadlet test: PASS"
      echo "units: $(count)"
      ls -1 "$qdir"
      echo "-- MCP unit --"
      cat "$mcp"
      echo "-- service unit --"
      cat "$svc"
    } > "$out"
  ''
