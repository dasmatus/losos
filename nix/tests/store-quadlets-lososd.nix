# Two install records exactly as lososd's store::cmd_install writes them
# (backend/store-core/src/launch.rs), and what losos-store-sync must make of them.
# Spliced into nix/tests/store-quadlets.nix; the shell runs there.
{ cfg }:
{
  records = ''
    # Two records exactly as lososd's store::cmd_install writes them: the
    # catalogue's display source and install reference, and the runtime,
    # package and command it resolved (backend/store-core/src/launch.rs).
    cat > "$state/installed/ins-0000000000000001.json" <<'JSON'
    { "id": "ins-0000000000000001", "itemId": "mcp:curated:sequential-thinking",
      "kind": "mcp", "name": "sequential-thinking", "source": "LosOS",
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
      "runtime": "dockerhub", "package": "docker.io/bitnami/redis:latest", "runAs": "notshared" }
    JSON
  '';

  checks = ''
    lmcp="$qdir/losos-store-mcp-ins-0000000000000001.container"
    lsvc="$stacks/store-ins-0000000000000002/next/stack.json"
    [[ -e "$lmcp" ]] || { echo "FAIL: lososd's MCP record got no unit"; exit 1; }
    [[ -e "$lsvc" ]] || { echo "FAIL: lososd's service record got no stack"; exit 1; }
    jq -e '.services.service.image == "docker.io/bitnami/redis:latest"' "$lsvc" > /dev/null || { echo "FAIL: lososd's service image"; exit 1; }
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
  '';
}
