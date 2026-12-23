# A unit test for the store's sync (modules/store/): the sync script the
# appliance runs, against fixtures on disk (no VM, no pulls). It proves: one
# MCP gives one .container unit; a Docker Hub service gives a stack for its
# account's Docker, routed through Traefik's lan-only middleware; every one
# keeps the app invariants (host network, unprivileged user, no new
# privileges or capabilities, volumes under the data dir); secrets sit in a 0600
# LoadCredential file or in a stack only root opens; group-writable or escalating records are refused; and
# adding or removing a record adds or removes exactly one; a service
# runs as the account its record names only while that side is open.
{ pkgs }:

let
  machine = pkgs.nixos {
    imports = [
      ../../modules/options.nix
      ../../modules/apps
      ../../modules/quadlets.nix
    ];
    users.users.notshared = {
      uid = 1000;
      isNormalUser = true;
      group = "notshared";
    };
    users.groups.notshared.gid = 1000;
    losos.store.enable = true;
    losos.docker.enable = true;
  };
  cfg = machine.config;
  sync = cfg.lososInternal.store.syncScript;
  lososd = import ./store-quadlets-lososd.nix { inherit cfg; };
  runas = import ./store-quadlets-runas.nix {
    inherit pkgs;
    inherit (pkgs) lib;
  };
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
    udir="$work/units"
    stacks="$work/stacks"
    mkdir -p "$state/installed" "$qdir" "$udir" "$work/traefik"

    export LOSOS_STORE_DIR="$state"
    export LOSOS_STORE_QUADLET_DIR="$qdir"
    export LOSOS_STORE_UNIT_DIR="$udir"
    export LOSOS_STORE_STACKS_DIR="$stacks"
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

    # A service's unit from before it was a stack goes, its record stays.
    touch "$udir/losos-store-service-svc-notes.service"

    ${lososd.records}
    ${runas.records}
    echo '=== sync 1: two MCPs, two services, two refusals ==='
    ${sync}/bin/losos-store-sync
    count() { find "$qdir" "$stacks" -mindepth 1 -maxdepth 1 ! -name ".*" | wc -l; }
    [[ "$(count)" == 4 ]] || { echo "FAIL: expected 4 units, got $(count)"; exit 1; }
    [[ -z "$(ls "$udir")" ]] || { echo "FAIL: an old unit is left"; ls "$udir"; exit 1; }
    ${lososd.checks}
    ${runas.checks}
    [[ -e "$qdir/losos-store-mcp-mcp-search.container" ]] || { echo "FAIL: MCP unit missing"; exit 1; }
    [[ -e "$stacks/store-svc-notes/next/stack.json" ]] || { echo "FAIL: service stack missing"; exit 1; }
    [[ ! -e "$qdir/losos-store-mcp-evil-install.container" ]] || { echo "FAIL: writable record got a unit"; exit 1; }
    [[ ! -e "$qdir/losos-store-mcp-evil-escalate.container" ]] || { echo "FAIL: escalation record got a unit"; exit 1; }

    mcp="$qdir/losos-store-mcp-mcp-search.container"
    svc="$stacks/store-svc-notes/next/stack.json"
    for line in 'Network=host' 'UserNS=keep-id' 'User=1000:1000' \
                 'NoNewPrivileges=true' 'DropCapability=all' \
                 'LoadCredential=store-values.env:' 'EnvironmentFile=%d/store-values.env'; do
      grep -Fq "$line" "$mcp" || { echo "FAIL: $mcp lacks $line"; exit 1; }
    done
    jq -e --arg data "$work/data/svc-notes" '
      (.services.service | .image == "docker.io/library/nginx:1.27-alpine"
        and .networks == ["host"] and .cap_drop == ["ALL"]
        and .volumes == [{ type: "bind", source: $data, target: "/data" }]
        and .deploy.update_config.failure_action == "rollback")
      and .networks.host.external' "$svc" > /dev/null || { echo "FAIL: $svc"; cat "$svc"; exit 1; }
    for f in "$mcp" "$svc"; do
      ! grep -Eqi 'rancher|kubeconfig|serviceaccount|privileged|cap_add|/etc:|/tmp/pwned' "$f" \
        || { echo "FAIL: $f carries an escalation directive"; exit 1; }
    done
    ! grep -Eq 'swordfish|hunter2' "$mcp" || { echo "FAIL: $mcp carries a secret"; exit 1; }
    for line in "Volume=$work/data/" 'ContainerName=losos-store-mcp-mcp-search' 'Image=${cfg.losos.store.mcpRuntimes.npm}'; do
      grep -Fq "$line" "$mcp" || { echo "FAIL: $mcp lacks $line"; exit 1; }
    done
    [[ "$(grep -c '^\[Container\]' "$mcp")" == 1 ]] || { echo "FAIL: MCP is not one container"; exit 1; }
    [[ "$(stat -c %a "$stacks/store-svc-notes")" == 700 ]] || { echo "FAIL: others can open the stack"; exit 1; }

    [[ "$(stat -c %a "$state/credentials/mcp-search/env")" == 600 ]] || { echo "FAIL: credential mode"; exit 1; }
    grep -Fq 'API_TOKEN=swordfish' "$state/credentials/mcp-search/env" || { echo "FAIL: secret not in credential file"; exit 1; }
    [[ ! -e "$state/credentials/svc-notes" ]] || { echo "FAIL: a service has a credential file"; exit 1; }
    jq -e '.unit == "losos-store-mcp-mcp-search.service" and .registry.transport.type == "stdio"
           and .registry.transport.command == "${pkgs.socat}/bin/socat"
           and (.registry | tostring | contains("swordfish") | not)' \
      "$state/mcp/mcp-search.json" > /dev/null || { echo "FAIL: MCP discovery manifest"; exit 1; }
    jq -e '.http.routers["losos-store-svc-notes"].middlewares == ["lan-only@file"]' \
      "$stacks/store-svc-notes/next/route" > /dev/null \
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

    { echo "targeted store quadlet test: PASS, $(count) units"; ls -1 "$qdir" "$stacks"; cat "$mcp" "$svc"; } > "$out"
  ''
