# Store quadlets: the contract with lososd and the MCP registry

`modules/store/` renders one rootless Podman `.container` file per installed
MCP server and one Swarm stack per installed service (`service-stack.nix`,
sent to the account's Docker by `modules/stacks.nix`). `losos.store.*` (options.nix)
holds the paths, ranges and allowlists.

## What the sync reads

`losos-store-sync` reads, in this order of preference:

1. `<stateDir>/store.json` — `installed` is an array of records or of ids;
2. `<stateDir>/installed.json` — `items` (or the array itself), the shape
   `backend/src/tag/mcps.rs::store_installed` reads;
3. every `<stateDir>/installed/<id>.json`.

The per-install file is authoritative for the contents. lososd
(`backend/store-core/src/launch.rs`) writes `runtime` (`npm`, `pip`, `cargo`,
`oci`, `dockerhub`), `package` (the package, or the image with its registry and
tag) and, when the package's default program is not the server, `command`. The
sync takes `runtime` over `source` and `package` over `installRef`, because
those two are the catalogue's display text ("LosOS", "npm:@scope/pkg"). A file
is used only if root owns it and it is not group/other writable. A record that
names a privilege (`privileged`, `cap_add`, `user`, `runAs`, `uid`, `volumes`,
`binds`, `devices`, `volumes`, `KUBECONFIG`, …) is refused in full: the
generator never receives those fields.

## What it writes

| Path | Contents |
| --- | --- |
| `<quadletDir>/losos-store-mcp-<id>.container` | one unit per MCP, into `losos-store-quadlets.target` (wanted by `multi-user.target`) |
| `/var/lib/losos-stacks/held/store-<id>/next/` | 0700 root, the stack of a service that is new or changed; `losos-store-stack@<id>` sends it and keeps it as `current`. A database's password is a Swarm secret and is in no file once it runs |
| `/var/lib/losos-stacks/held/store-<id>/stores/` | 0700 root, the Compose file of the service as the Store has it, and its secrets as files, for the editor to start from |
| `/var/lib/losos/store/sources/<id>/source/` | 0700 root, the Compose file an administrator wrote for the service; its record then has `compose: {revision, storesPort}`. The sync shapes it with `losos-app-shape --service`; a refusal is reported and leaves the version that runs |
| `/var/lib/losos/store/sources/<id>/source.worked/` | the last of those files that ran |
| `<stateDir>/credentials/<id>/env` | 0600, an MCP's values from `values` — loaded with `LoadCredential=store-values.env:` and read with `EnvironmentFile=%d/store-values.env`; no unit file ever contains a value |
| `<stateDir>/mcp/<id>.json` | MCP discovery manifest, no secrets |
| `<stateDir>/services/<id>.json` | service discovery manifest |
| `<stateDir>/launchers/<id>/*.sh` | npm/pip/cargo launcher and, for stdio, the socat bridge |
| `<traefikDir>/losos-store-<id>.yml` | LAN-only route for a service with `values.frontPort` |

A manifest has this form:

```json
{
  "id": "mcp-search", "name": "…", "kind": "mcp", "target": "assistant",
  "assistantSlug": "losos", "transport": "stdio",
  "unit": "losos-store-mcp-mcp-search.service",
  "container": "losos-store-mcp-mcp-search",
  "endpoint": "unix:/run/losos-store/mcp-search/mcp.sock",
  "registry": {
    "slug": "mcp-search", "display": "…", "enabled": true, "owner": "everyone",
    "transport": {
      "type": "stdio",
      "command": "/nix/store/…-socat/bin/socat",
      "args": ["-", "UNIX-CONNECT:/run/losos-store/mcp-search/mcp.sock"]
    }
  }
}
```

`registry` is a `McpEntry` as `backend/src/tag/mcps.rs` deserialises it, so the
registry worker can read one manifest per install rather than parsing a unit. A
stdio MCP runs inside the container; `socat` bridges its stdio to the Unix
socket on the host, and the registry's stdio client connects to that socket
with literal arguments and a cleared environment. An HTTP MCP lists a loopback
`http://127.0.0.1:<port>` endpoint. Note that lososd reads every manifest under
`mcp/` into the registry of a turn (`tag::mcps::load_with_store`) while the
connection gate (`losos-gate`) is open, granted to the assistant it was
installed into, or to every assistant for a box install. The socket is under
`/run/losos-store/<id>/`, not the account's `/run/user`, because lososd runs
with `ProtectHome=true`.

## How lososd triggers it

`systemd.services.lososd.environment` contains:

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
`losos-store-watch.path` unit detect the change in `installed/`, the one
folder it watches. The sync is idempotent: it
rewrites one file per live record and deletes the files of records that were
removed. `LOSOS_STORE_DRY_RUN=1` writes files but does not call systemd; the
targeted test at `nix/tests/store-quadlets.nix` uses it.

## Security invariants

Every generated MCP unit has `Network=host`, `UserNS=keep-id`,
`User=1000:1000`, `NoNewPrivileges=true`, `CapabilityBoundingSet=` (the same
limits a stack's service has under Docker), a
`Volume` only under `losos.store.dataDir`, no cluster credentials and no
secrets. OCI refs must start with an allowlisted registry; npm/pip/cargo
packages run from allowlisted runtime images. HTTP MCP ports are outside the
apps' LAN range and rejected from every non-loopback interface by the
firewall.
