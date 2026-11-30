# Store quadlets: the contract with lososd and the MCP registry

`modules/quadlets.nix` (with the sync Bash inline, every external command
interpolated as an absolute store path) renders one rootless Podman
`.container` file per installed store item. `losos.store.*` (options.nix)
holds the paths, ranges and allowlists.

## What the sync reads

`losos-store-sync` reads, in this order of preference:

1. `<stateDir>/store.json` — `installed` is an array of records or of ids;
2. `<stateDir>/installed.json` — `items` (or the array itself), the shape
   `backend/src/tag/mcps.rs::store_installed` reads;
3. every `<stateDir>/installed/<id>.json`.

The per-install file is authoritative for the contents. A file is honoured
only if root owns it and it is not group/other writable. A record that names
a privilege (`privileged`, `cap_add`, `user`, `runAs`, `uid`, `volumes`,
`binds`, `devices`, `volumes`, `KUBECONFIG`, …) is refused in full: the
generator never sees those fields.

## What it writes

| Path | Contents |
| --- | --- |
| `<quadletDir>/losos-store-{mcp\|service}-<id>.container` | one unit per install, into `losos-store-quadlets.target` (wanted by `multi-user.target`) |
| `<stateDir>/credentials/<id>/env` | 0600, values from `values` — loaded with `LoadCredential=store-values.env:` and read with `EnvironmentFile=%d/store-values.env`; no unit file ever contains a value |
| `<stateDir>/mcp/<id>.json` | MCP discovery manifest, no secrets |
| `<stateDir>/services/<id>.json` | service discovery manifest |
| `<stateDir>/launchers/<id>/*.sh` | npm/pip/cargo launcher and, for stdio, the socat bridge |
| `<traefikDir>/losos-store-<id>.yml` | LAN-only route for a service with `values.frontPort` |

A manifest is shaped as:

```json
{
  "id": "mcp-search", "name": "…", "kind": "mcp", "target": "assistant",
  "assistantSlug": "losos", "transport": "stdio",
  "unit": "losos-store-mcp-mcp-search.service",
  "container": "losos-store-mcp-mcp-search",
  "endpoint": "unix:/run/user/1000/losos-store/mcp-search/mcp.sock",
  "registry": {
    "slug": "mcp-search", "display": "…", "enabled": true, "owner": "everyone",
    "transport": {
      "type": "stdio",
      "command": "/nix/store/…-socat/bin/socat",
      "args": ["-", "UNIX-CONNECT:/run/user/1000/losos-store/mcp-search/mcp.sock"]
    }
  }
}
```

`registry` is a `McpEntry` as `backend/src/tag/mcps.rs` deserialises it, so
the registry worker can read one manifest per install rather than parsing a
unit. A stdio MCP runs inside the container; `socat` bridges its stdio to
the Unix socket on the host, and the registry's stdio client connects to
that socket with literal arguments and a cleared environment. An HTTP MCP
lists a loopback `http://127.0.0.1:<port>` endpoint. Note that
`McpEntry::checked()` currently refuses loopback URLs, so HTTP MCPs need a
stdio-side bridge (or an explicit registry policy change) before they can be
registered there; the stdio path works unchanged.

## How lososd triggers it

`systemd.services.lososd.environment` carries:

```
LOSOS_STORE_SYNC_JOB        absolute path of losos-store-sync
LOSOS_STORE_STATE_DIR       store state dir
LOSOS_STORE_QUADLET_DIR     generated unit dir
LOSOS_STORE_INSTALLED_FILE  installed.json (the registry worker's file)
LOSOS_STORE_INSTALLED_DIR   installed/ (the per-install records)
LOSOS_STORE_MCP_DIR         MCP discovery manifests
LOSOS_STORE_SERVICES_DIR    service discovery manifests
```

Call `LOSOS_STORE_SYNC_JOB` after writing or removing a record, or let the
`losos-store-watch.path` unit catch the change. The sync is idempotent: it
rewrites one file per live record and deletes the files of records that went
away. `LOSOS_STORE_DRY_RUN=1` writes files but does not touch systemd; the
targeted test at `nix/tests/store-quadlets.nix` uses it.

## Security invariants

Every generated unit carries `Network=host`, `UserNS=keep-id`,
`User=1000:1000`, `NoNewPrivileges=true`, `CapabilityBoundingSet=` (the same
hardening `backend/src/compose.rs` puts in a shaped Compose service), a
`Volume` only under `losos.store.dataDir`, no cluster credentials and no
secrets. OCI refs must start with an allowlisted registry; npm/pip/cargo
packages run from allowlisted runtime images. HTTP MCP ports are outside the
apps' LAN range and rejected from every non-loopback interface by the
firewall.
